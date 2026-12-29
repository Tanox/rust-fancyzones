//! 窗口移动与拖拽外观：DWM 边框修正后的位置设置、吸附、恢复尺寸与透明效果。

use std::ffi::c_void;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::zones::PixelZone;

pub fn window_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut rect);
    }
    rect
}

fn frame_bounds(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut rect = RECT::default();
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rect as *mut RECT as *mut c_void,
            std::mem::size_of::<RECT>() as u32,
        )
        .ok()?;
        if rect.right > rect.left && rect.bottom > rect.top {
            Some(rect)
        } else {
            None
        }
    }
}

/// 把目标分区矩形换算成窗口外框矩形（补偿 DWM 不可见边框；不可缩放窗口保持原尺寸）。
pub fn adjust_rect_for_window(hwnd: HWND, target: RECT) -> RECT {
    let mut out = target;
    let win = window_rect(hwnd);
    if let Some(frame) = frame_bounds(hwnd) {
        out.left -= frame.left - win.left;
        out.right -= frame.right - win.right;
        out.bottom -= frame.bottom - win.bottom;
    }
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        if style & WS_SIZEBOX.0 == 0 {
            out.right = out.left + (win.right - win.left);
            out.bottom = out.top + (win.bottom - win.top);
        }
    }
    out
}

/// 把窗口移动到目标矩形（不激活、不改 Z 序；最大化/最小化窗口先恢复再移动）。
pub fn move_window_to(hwnd: HWND, target: RECT) {
    unsafe {
        let mut wp = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        let _ = GetWindowPlacement(hwnd, &mut wp);
        let minimized = wp.showCmd == SW_SHOWMINIMIZED.0 as u32;
        let maximized = wp.showCmd == SW_SHOWMAXIMIZED.0 as u32;
        if !minimized && !maximized {
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOCOPYBITS;
            let _ = SetWindowPos(
                hwnd,
                None,
                target.left,
                target.top,
                target.right - target.left,
                target.bottom - target.top,
                flags,
            );
            return;
        }
        if minimized {
            wp.showCmd = SW_RESTORE.0 as u32;
        }
        if maximized {
            wp.flags &= !WPF_RESTORETOMAXIMIZED;
            wp.showCmd = SW_RESTORE.0 as u32;
        }
        if !IsWindowVisible(hwnd).as_bool() {
            wp.showCmd = SW_HIDE.0 as u32;
        }
        wp.rcNormalPosition = target;
        wp.flags |= WPF_ASYNCWINDOWPLACEMENT;
        let _ = SetWindowPlacement(hwnd, &wp);
        if maximized && IsWindowVisible(hwnd).as_bool() {
            // 同步设置新位置后再最大化，避免两次异步放置竞态
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
            let _ = SetWindowPos(
                hwnd,
                None,
                target.left,
                target.top,
                target.right - target.left,
                target.bottom - target.top,
                flags,
            );
            wp.showCmd = SW_SHOWMAXIMIZED.0 as u32;
            wp.flags &= !WPF_ASYNCWINDOWPLACEMENT;
            let _ = SetWindowPlacement(hwnd, &wp);
        }
    }
}

/// 分区矩形的并集（吸附目标矩形）；无命中分区时返回 `None`。
pub fn union_rect(zones: &[PixelZone], ids: &[usize]) -> Option<RECT> {
    let mut combined: Option<RECT> = None;
    for zone in zones.iter().filter(|z| ids.contains(&z.id)) {
        combined = Some(match combined {
            Some(c) => RECT {
                left: c.left.min(zone.rect.left),
                top: c.top.min(zone.rect.top),
                right: c.right.max(zone.rect.right),
                bottom: c.bottom.max(zone.rect.bottom),
            },
            None => zone.rect,
        });
    }
    combined
}

/// 把窗口吸附到若干分区的并集矩形。
pub fn snap_to_zones(hwnd: HWND, zones: &[PixelZone], ids: &[usize]) -> Option<RECT> {
    let rect = union_rect(zones, ids)?;
    let adjusted = adjust_rect_for_window(hwnd, rect);
    move_window_to(hwnd, adjusted);
    Some(adjusted)
}

#[path = "window_state.rs"]
mod window_state;
#[cfg(test)]
use window_state::transparency_map;
pub use window_state::{
    forget_window, has_saved_size, restore_window_rect, restore_window_size, save_window_size,
    set_drag_transparency,
};

#[cfg(test)]
#[path = "window_move_tests.rs"]
mod tests;
