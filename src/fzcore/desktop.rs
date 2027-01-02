//! 虚拟桌面感知（对齐上游 `VirtualDesktop` 与 `FancyZones::SyncVirtualDesktops`）：
//! 从注册表读取当前虚拟桌面 GUID 与桌面列表，启动/切换桌面时同步按应用分区历史，
//! 并用 `IVirtualDesktopManager` 排除非当前桌面的窗口。

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde_json::{json, Value};
use windows::core::GUID;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};

#[path = "desktop_reg.rs"]
mod reg;
use reg::{guid_from_bytes, guid_to_string, guids_from_bytes, read_binary};

use crate::ids::NULL_GUID;
use crate::json_util::text;
use crate::store;

const KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops";
const CURRENT_VALUE: &str = "CurrentVirtualDesktop";
const IDS_VALUE: &str = "VirtualDesktopIDs";
const LAST_USED_FILE: &str = "last-used-virtual-desktop.json";
const LAST_USED_KEY: &str = "last-used-virtual-desktop";

fn current_guid() -> Option<GUID> {
    if let Some(g) = read_binary(KEY_PATH, CURRENT_VALUE).and_then(|b| guid_from_bytes(&b)) {
        return Some(g);
    }
    // 本会话尚未切换过虚拟桌面时注册表可能没有 CurrentVirtualDesktop：退回桌面列表首项（主桌面）
    read_binary(KEY_PATH, IDS_VALUE).and_then(|b| guids_from_bytes(&b).first().copied())
}

/// 当前桌面 GUID 的缓存有效期（毫秒）：`current()` 会被轮询高频调用，
/// 500ms 内直接复用上次结果，避免每次轮询都读注册表。
const CACHE_TTL_MS: u64 = 500;

/// `(读取时刻 tick, 桌面 GUID)`；GUID 为空表示尚未缓存。
static ROOT_CACHE: OnceLock<Mutex<(u64, String)>> = OnceLock::new();

/// 当前虚拟桌面 GUID 字符串（读取失败时为 `NULL_GUID`）；`CACHE_TTL_MS` 内复用上次读取结果。
pub fn current() -> String {
    let cache = ROOT_CACHE.get_or_init(|| Mutex::new((0, String::new())));
    // SAFETY: 无入参、无指针，只读系统启动以来的毫秒计数。
    let now = unsafe { GetTickCount64() };
    if let Ok(guard) = cache.lock() {
        if !guard.1.is_empty() && now.saturating_sub(guard.0) < CACHE_TTL_MS {
            return guard.1.clone();
        }
    }
    let value = current_guid().map_or_else(|| NULL_GUID.to_string(), guid_to_string);
    if let Ok(mut guard) = cache.lock() {
        *guard = (now, value.clone());
    }
    value
}

/// 测试用：清空 `current()` 的缓存，让下一次调用重新读注册表。
#[cfg(test)]
pub(crate) fn reset_cache() {
    if let Some(cache) = ROOT_CACHE.get() {
        if let Ok(mut guard) = cache.lock() {
            *guard = (0, String::new());
        }
    }
}

/// 当前存在的虚拟桌面 GUID 字符串列表（读取失败时为空）。
pub fn active_ids() -> Vec<String> {
    let bytes = read_binary(KEY_PATH, IDS_VALUE).unwrap_or_default();
    guids_from_bytes(&bytes)
        .into_iter()
        .map(guid_to_string)
        .collect()
}

fn last_used_file() -> PathBuf {
    store::config_dir().join(LAST_USED_FILE)
}

fn read_last_used() -> String {
    std::fs::read_to_string(last_used_file())
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .map(|v| text(v.get(LAST_USED_KEY)))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| NULL_GUID.to_string())
}

fn save_last_used(id: &str) {
    let json = json!({ LAST_USED_KEY: id }).to_string();
    let _ = store::write_verified(&last_used_file(), &json);
}

static LAST_SEEN: OnceLock<Mutex<String>> = OnceLock::new();

fn last_seen() -> &'static Mutex<String> {
    LAST_SEEN.get_or_init(|| Mutex::new(String::new()))
}

/// 启动时调用：持久化当前桌面并同步上次使用桌面的分区历史。
pub fn init() {
    let current = current();
    let last_used = read_last_used();
    if !current.eq_ignore_ascii_case(&last_used) {
        save_last_used(&current);
    }
    super::app_history::sync_virtual_desktops(&current, &last_used, &active_ids());
    *last_seen().lock().unwrap_or_else(|e| e.into_inner()) = current;
}

/// 定时轮询虚拟桌面切换；切换后同步历史并返回 `true`（调用方需让显示器缓存失效）。
pub fn poll() -> bool {
    let current = current();
    let previous = {
        let mut guard = last_seen().lock().unwrap_or_else(|e| e.into_inner());
        if guard.eq_ignore_ascii_case(&current) {
            return false;
        }
        std::mem::replace(&mut *guard, current.clone())
    };
    if previous.is_empty() {
        // 未执行 init（探针等路径）：只记录当前桌面
        return false;
    }
    save_last_used(&current);
    super::app_history::sync_virtual_desktops(&current, &previous, &active_ids());
    true
}

thread_local! {
    /// 每线程复用一个 `IVirtualDesktopManager`：每次 `CoCreateInstance` 都新建 COM 对象太浪费，
    /// 且 COM 套间对象本来只能在本线程用。创建失败时不缓存，下次再试。
    static MANAGER: RefCell<Option<IVirtualDesktopManager>> = const { RefCell::new(None) };
}

/// 窗口是否位于当前虚拟桌面（查询失败时按 `true` 放行，不阻塞吸附）。
pub fn is_window_on_current(hwnd: HWND) -> bool {
    super::com::ensure();
    MANAGER.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            // SAFETY: `VirtualDesktopManager` 是系统内置 COM 类，`None` 表示不聚合；产出的接口
            // 存进本线程的 `MANAGER`，随线程结束释放。
            let created = unsafe {
                CoCreateInstance::<_, IVirtualDesktopManager>(
                    &VirtualDesktopManager,
                    None,
                    CLSCTX_ALL,
                )
            };
            match created {
                Ok(manager) => *slot = Some(manager),
                Err(_) => return true,
            }
        }
        let Some(manager) = slot.as_ref() else {
            return true;
        };
        // SAFETY: `manager` 是本线程复用的 COM 接口指针（活到线程结束）；`hwnd` 可能已销毁，
        // 该查询对任意句柄只返回布尔，失败按「在当前桌面」放行。
        unsafe {
            manager
                .IsWindowOnCurrentVirtualDesktop(hwnd)
                .map(|on| on.as_bool())
                .unwrap_or(true)
        }
    })
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
