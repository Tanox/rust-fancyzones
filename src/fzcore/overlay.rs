//! 分区高亮覆盖层：每个显示器一个置顶、点击穿透、不抢焦点的分层窗口，
//! 用 GDI 绘制分区底色/边框/高亮分区/分区编号；背景用色键抠透明，整体透明度取设置。

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::monitor::MonitorGeom;
use super::rect::RectExt;
use super::settings::Settings;
use super::zones::PixelZone;

#[path = "overlay_paint.rs"]
mod overlay_paint;
use overlay_paint::{overlay_proc, KEY_COLOR};

struct Payload {
    zones: Vec<RECT>,
    highlighted: Vec<usize>,
    zone_color: COLORREF,
    border_color: COLORREF,
    highlight_color: COLORREF,
    number_color: COLORREF,
    show_number: bool,
    dpi: u32,
}

struct Registry {
    /// 显示器句柄 → 覆盖层窗口句柄（存原始指针值以满足 `Send`）
    windows: HashMap<isize, isize>,
}

fn as_hwnd(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}

static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
static PAYLOADS: OnceLock<Mutex<HashMap<isize, Payload>>> = OnceLock::new();
static CLASS_READY: AtomicBool = AtomicBool::new(false);

fn registry() -> &'static Mutex<Registry> {
    REGISTRY.get_or_init(|| {
        Mutex::new(Registry {
            windows: HashMap::new(),
        })
    })
}

fn payloads() -> &'static Mutex<HashMap<isize, Payload>> {
    PAYLOADS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn rgb(color: (u8, u8, u8)) -> COLORREF {
    COLORREF(color.0 as u32 | ((color.1 as u32) << 8) | ((color.2 as u32) << 16))
}

/// 注册覆盖层窗口类；注册失败时保持未就绪，下次调用可重试。
fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide("FancyZones_ZonesOverlay");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(overlay_proc),
            hInstance: HINSTANCE(instance.0),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(name.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return false;
        }
        CLASS_READY.store(true, Ordering::Release);
        true
    }
}

/// 在指定显示器上显示（或更新）覆盖层并高亮指定分区。
pub fn show_for(
    monitor: &MonitorGeom,
    zones: &[PixelZone],
    highlighted: &[usize],
    settings: &Settings,
) {
    if !ensure_class() {
        return;
    }
    unsafe {
        let hwnd = {
            let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
            match reg.windows.get(&monitor.handle).copied() {
                Some(raw) => as_hwnd(raw),
                None => {
                    let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
                        return;
                    };
                    let class = platform::wide("FancyZones_ZonesOverlay");
                    let title = platform::wide("FancyZones_ZonesOverlay");
                    let ex = WS_EX_TOPMOST
                        | WS_EX_TOOLWINDOW
                        | WS_EX_LAYERED
                        | WS_EX_TRANSPARENT
                        | WS_EX_NOACTIVATE;
                    let Ok(hwnd) = CreateWindowExW(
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
                    ) else {
                        return;
                    };
                    reg.windows.insert(monitor.handle, hwnd.0 as isize);
                    hwnd
                }
            }
        };
        {
            let mut map = payloads().lock().unwrap_or_else(|e| e.into_inner());
            map.insert(
                hwnd.0 as isize,
                Payload {
                    zones: zones.iter().map(|z| z.rect).collect(),
                    highlighted: highlighted.to_vec(),
                    zone_color: rgb(settings.zone_color),
                    border_color: rgb(settings.zone_border_color),
                    highlight_color: rgb(settings.zone_highlight_color),
                    number_color: rgb(settings.zone_number_color),
                    show_number: settings.show_zone_number,
                    dpi: monitor.dpi,
                },
            );
        }
        let alpha = ((settings.highlight_opacity * 2 + 15).clamp(30, 200)) as u8;
        let _ = SetLayeredWindowAttributes(hwnd, KEY_COLOR, alpha, LWA_COLORKEY | LWA_ALPHA);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            monitor.work.left,
            monitor.work.top,
            monitor.work.width(),
            monitor.work.height(),
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        // 只标脏不强制同步绘制：由消息循环合并到下一轮 WM_PAINT，缩短持锁与事件处理时间
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

/// 隐藏某块显示器的覆盖层。
pub fn hide_for(monitor_handle: isize) {
    let raw = {
        let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        reg.windows.get(&monitor_handle).copied()
    };
    if let Some(raw) = raw {
        unsafe {
            let _ = ShowWindow(as_hwnd(raw), SW_HIDE);
        }
    }
}

/// 隐藏全部覆盖层。
pub fn hide_all() {
    let handles: Vec<isize> = {
        let reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        reg.windows.values().copied().collect()
    };
    for raw in handles {
        unsafe {
            let _ = ShowWindow(as_hwnd(raw), SW_HIDE);
        }
    }
}

/// 进程退出前销毁覆盖层窗口（句柄留在注册表里也无妨，进程马上结束）。
pub fn destroy_all() {
    let handles: Vec<isize> = {
        let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        reg.windows.drain().map(|(_, raw)| raw).collect()
    };
    for raw in handles {
        unsafe {
            let _ = DestroyWindow(as_hwnd(raw));
        }
    }
}
