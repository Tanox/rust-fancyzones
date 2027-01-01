//! 分区高亮覆盖层：每个显示器一个置顶、点击穿透、不抢焦点的分层窗口，
//! 用 GDI 绘制分区底色/边框/高亮分区/分区编号；背景用色键抠透明，整体透明度取设置。
//! 呈现细节（只在必要时改分层属性/位置、同步补画）见 `overlay_present`。

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex, OnceLock};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::monitor::MonitorGeom;
use super::overlay_render::{client_rects, zone_style, ZoneStyle};
use super::rect::RectExt;
use super::settings::Settings;
use super::zones::PixelZone;

#[path = "overlay_paint.rs"]
mod overlay_paint;
use overlay_paint::ensure_class;
#[path = "overlay_present.rs"]
mod overlay_present;

/// 覆盖层一次绘制需要的全部数据（与上次相同就不必重画）。
#[derive(Clone, PartialEq)]
struct Payload {
    zones: Vec<RECT>,
    highlighted: Vec<usize>,
    style: ZoneStyle,
    preview: Option<Preview>,
}

/// 旋转预览的绘制负载：窗口轮廓（客户区坐标）与显示器内容编号。
#[derive(Clone, PartialEq)]
pub(super) struct Preview {
    pub(super) outlines: Vec<RECT>,
    pub(super) number: usize,
}

struct Registry {
    /// 显示器句柄 → 覆盖层窗口句柄（存原始指针值以满足 `Send`）
    windows: HashMap<isize, isize>,
}

fn as_hwnd(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}

static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
/// 每个窗口的绘制负载只读共享：`WM_PAINT` 每帧取一份 `Arc` 引用，不再整份拷贝。
static PAYLOADS: OnceLock<Mutex<HashMap<isize, Arc<Payload>>>> = OnceLock::new();

fn registry() -> &'static Mutex<Registry> {
    REGISTRY.get_or_init(|| {
        Mutex::new(Registry {
            windows: HashMap::new(),
        })
    })
}

fn payloads() -> &'static Mutex<HashMap<isize, Arc<Payload>>> {
    PAYLOADS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 取（或首次创建）某显示器的覆盖层窗口句柄。
fn window_for(monitor: &MonitorGeom) -> Option<HWND> {
    if !ensure_class() {
        return None;
    }
    let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(raw) = reg.windows.get(&monitor.handle).copied() {
        return Some(as_hwnd(raw));
    }
    unsafe {
        let instance = GetModuleHandleW(PCWSTR::null()).ok()?;
        let class = platform::wide("rust-fancyzones-zones-overlay");
        let title = platform::wide("rust-fancyzones-zones-overlay");
        let ex =
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(
            ex,
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            monitor.work.left,
            monitor.work.top,
            monitor.work.width(),
            monitor.work.height(),
            None,
            None,
            Some(HINSTANCE(instance.0)),
            None,
        )
        .ok()?;
        reg.windows.insert(monitor.handle, hwnd.0 as isize);
        Some(hwnd)
    }
}

/// 按设置透明度定位并显示覆盖层窗口（必要时才改分层属性/位置，随后同步补画一帧）。
/// `content_changed` 为 false 时不重画——同一分区内的连续悬停不再整窗重绘。
fn present(hwnd: HWND, monitor: &MonitorGeom, settings: &Settings, content_changed: bool) {
    overlay_present::show(hwnd, monitor, settings, content_changed);
}

/// 在指定显示器上显示（或更新）覆盖层并高亮指定分区。
pub fn show_for(
    monitor: &MonitorGeom,
    zones: &[PixelZone],
    highlighted: &[usize],
    settings: &Settings,
) {
    let Some(hwnd) = window_for(monitor) else {
        return;
    };
    let payload = Payload {
        zones: client_rects(monitor.work, zones),
        highlighted: highlighted.to_vec(),
        style: zone_style(settings, monitor.dpi),
        preview: None,
    };
    let changed = {
        let mut map = payloads().lock().unwrap_or_else(|e| e.into_inner());
        match map.get(&(hwnd.0 as isize)) {
            Some(previous) if previous.as_ref() == &payload => false,
            _ => {
                map.insert(hwnd.0 as isize, Arc::new(payload));
                true
            }
        }
    };
    present(hwnd, monitor, settings, changed);
}

#[path = "overlay_preview.rs"]
mod preview;
pub(crate) use preview::show_preview;

/// 隐藏某块显示器的覆盖层。
pub fn hide_for(monitor_handle: isize) {
    let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
    let raw = reg.windows.get(&monitor_handle).copied();
    drop(reg);
    if let Some(raw) = raw {
        let hwnd = as_hwnd(raw);
        let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        overlay_present::forget(hwnd);
    }
}

/// 隐藏全部覆盖层。
pub fn hide_all() {
    let handles: Vec<isize> = {
        let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        reg.windows.values().copied().collect()
    };
    for raw in handles {
        let hwnd = as_hwnd(raw);
        let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        overlay_present::forget(hwnd);
    }
}

/// 进程退出前销毁覆盖层窗口（句柄留在注册表里也无妨，进程马上结束）。
pub fn destroy_all() {
    let handles: Vec<isize> = {
        let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        reg.windows.drain().map(|(_, raw)| raw).collect()
    };
    for raw in handles {
        let _ = unsafe { DestroyWindow(as_hwnd(raw)) };
    }
}

/// 清理失效覆盖层（显示器热插拔 / 分辨率变更后调用）：窗口已销毁，或其显示器已不在当前
/// 显示器集合中的条目，连同覆盖层窗口一起销毁并移出注册表与绘制负载。
pub fn prune() {
    let alive: Vec<isize> = super::monitor::all().iter().map(|m| m.handle).collect();
    let dead: Vec<(isize, isize)> = {
        let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        let stale = reg.windows.iter().filter(|(m, r)| {
            !alive.contains(m) || !unsafe { IsWindow(Some(as_hwnd(**r))).as_bool() }
        });
        stale.map(|(m, r)| (*m, *r)).collect()
    };
    for (monitor, raw) in dead {
        let _ = unsafe { DestroyWindow(as_hwnd(raw)) };
        let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        reg.windows.remove(&monitor);
        let mut map = payloads().lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&raw);
    }
}
