//! 虚拟桌面感知（对齐上游 `VirtualDesktop` 与 `FancyZones::SyncVirtualDesktops`）：
//! 从注册表读取当前虚拟桌面 GUID 与桌面列表，启动/切换桌面时同步按应用分区历史，
//! 并用 `IVirtualDesktopManager` 排除非当前桌面的窗口。

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde_json::{json, Value};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_BINARY,
    REG_VALUE_TYPE,
};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};

use crate::ids::NULL_GUID;
use crate::json_util::text;
use crate::platform;
use crate::store;

const KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops";
const CURRENT_VALUE: &str = "CurrentVirtualDesktop";
const IDS_VALUE: &str = "VirtualDesktopIDs";
const LAST_USED_FILE: &str = "last-used-virtual-desktop.json";
const LAST_USED_KEY: &str = "last-used-virtual-desktop";

/// 注册表 `REG_BINARY` 值原始字节（键或值不存在时返回 `None`）。
fn read_binary(key_path: &str, name: &str) -> Option<Vec<u8>> {
    unsafe {
        let (path, value) = (platform::wide(key_path), platform::wide(name));
        let mut key = HKEY::default();
        let opened = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            Some(0),
            KEY_READ,
            &mut key,
        );
        if opened != ERROR_SUCCESS {
            return None;
        }
        let mut size = 0u32;
        let sized = RegQueryValueExW(
            key,
            PCWSTR(value.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        );
        let mut buf = vec![
            0u8;
            if sized == ERROR_SUCCESS {
                size as usize
            } else {
                0
            }
        ];
        let mut kind = REG_VALUE_TYPE::default();
        let read = RegQueryValueExW(
            key,
            PCWSTR(value.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        let _ = RegCloseKey(key);
        if read != ERROR_SUCCESS || kind != REG_BINARY || size == 0 {
            return None;
        }
        buf.truncate(size as usize);
        Some(buf)
    }
}

/// 注册表按小端 GUID 布局存的 16 字节。
pub(super) fn guid_from_bytes(bytes: &[u8]) -> Option<GUID> {
    let head: [u8; 16] = bytes.get(..16)?.try_into().ok()?;
    let d1 = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let d2 = u16::from_le_bytes([head[4], head[5]]);
    let d3 = u16::from_le_bytes([head[6], head[7]]);
    let d4: [u8; 8] = head[8..16].try_into().ok()?;
    Some(GUID::from_values(d1, d2, d3, d4))
}

/// 与 `NULL_GUID` 一致的 `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` 大写格式。
pub(super) fn guid_to_string(g: GUID) -> String {
    let d = g.data4;
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        g.data1, g.data2, g.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]
    )
}

fn guids_from_bytes(bytes: &[u8]) -> Vec<GUID> {
    let (chunks, _) = bytes.as_chunks::<16>();
    chunks
        .iter()
        .filter_map(|chunk| guid_from_bytes(chunk))
        .collect()
}

fn current_guid() -> Option<GUID> {
    if let Some(g) = read_binary(KEY_PATH, CURRENT_VALUE).and_then(|b| guid_from_bytes(&b)) {
        return Some(g);
    }
    // 本会话尚未切换过虚拟桌面时注册表可能没有 CurrentVirtualDesktop：退回桌面列表首项（主桌面）
    read_binary(KEY_PATH, IDS_VALUE).and_then(|b| guids_from_bytes(&b).first().copied())
}

/// 当前虚拟桌面 GUID 字符串（读取失败时为 `NULL_GUID`）。
pub fn current() -> String {
    current_guid().map_or_else(|| NULL_GUID.to_string(), guid_to_string)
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

/// 窗口是否位于当前虚拟桌面（查询失败时按 `true` 放行，不阻塞吸附）。
pub fn is_window_on_current(hwnd: HWND) -> bool {
    super::com::ensure();
    unsafe {
        let Ok(manager) =
            CoCreateInstance::<_, IVirtualDesktopManager>(&VirtualDesktopManager, None, CLSCTX_ALL)
        else {
            return true;
        };
        manager
            .IsWindowOnCurrentVirtualDesktop(hwnd)
            .map(|on| on.as_bool())
            .unwrap_or(true)
    }
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
