//! 旋转预览用的窗口轮廓收集（对齐上游 `CollectWindowRotationSnapshots` 与
//! `WorkArea::ShowMonitorRotationPreview` 的窗口矩形处理）。

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONULL};

use super::rotation_numbers::{is_drawable, shrink_rect, OUTLINE_SCALE};
use super::settings::Settings;

/// 一个可处理窗口的屏幕矩形与其所在显示器句柄。
pub(super) struct Snapshot {
    monitor: isize,
    rect: RECT,
}

/// 枚举当前桌面上可手动处理的顶层窗口，记录显示器与屏幕矩形。
pub(super) fn collect_snapshots(settings: &Settings) -> Vec<Snapshot> {
    let list = super::window_enum::top_level_windows();
    let mut out = Vec::new();
    for hwnd in list {
        if !super::window::is_processable(hwnd, settings) {
            continue;
        }
        let rect = super::window::window_rect(hwnd);
        if rect.right <= rect.left || rect.bottom <= rect.top {
            continue;
        }
        // SAFETY: `hwnd` 刚由本函数枚举并筛过；`MONITOR_DEFAULTTONULL` 让失效窗口返回空句柄
        // 而非默认显示器，返回的 `HMONITOR` 只当标识比较、不释放。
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
