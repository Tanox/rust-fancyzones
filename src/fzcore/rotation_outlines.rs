//! 旋转预览用的窗口轮廓收集（对齐上游 `CollectWindowRotationSnapshots` 与
//! `WorkArea::ShowMonitorRotationPreview` 的窗口矩形处理）。

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONULL};
use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

use super::rotation_numbers::{is_drawable, shrink_rect, OUTLINE_SCALE};
use super::settings::Settings;

/// 一个可处理窗口的屏幕矩形与其所在显示器句柄。
pub(super) struct Snapshot {
    monitor: isize,
    rect: RECT,
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
    let list = &mut *(data.0 as *mut Vec<HWND>);
    list.push(hwnd);
    BOOL(1)
}

/// 枚举当前桌面上可手动处理的顶层窗口，记录显示器与屏幕矩形。
pub(super) fn collect_snapshots(settings: &Settings) -> Vec<Snapshot> {
    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut Vec<HWND> as isize));
    }
    let mut out = Vec::new();
    for hwnd in list {
        if !super::window::is_processable(hwnd, settings) {
            continue;
        }
        let rect = super::window::window_rect(hwnd);
        if rect.right <= rect.left || rect.bottom <= rect.top {
            continue;
        }
        let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL) };
        if hmon.0.is_null() {
            continue;
        }
        out.push(Snapshot {
            monitor: hmon.0 as isize,
            rect,
        });
    }
    out
}

/// 某块显示器上的窗口轮廓：按 0.82 收缩并丢弃小于 18px 的矩形。
pub(super) fn outlines_for(snapshots: &[Snapshot], monitor: isize) -> Vec<RECT> {
    snapshots
        .iter()
        .filter(|s| s.monitor == monitor)
        .map(|s| shrink_rect(s.rect, OUTLINE_SCALE))
        .filter(is_drawable)
        .collect()
}
