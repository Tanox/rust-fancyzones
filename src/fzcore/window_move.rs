//! 窗口移动与拖拽外观：DWM 边框修正后的位置设置、吸附、恢复尺寸与透明效果。

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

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

/// 用 `SetWindowPlacement` 把窗口移动到目标矩形（最大化窗口先恢复再移动）。
pub fn move_window_to(hwnd: HWND, target: RECT) {
    unsafe {
        let mut wp = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        let _ = GetWindowPlacement(hwnd, &mut wp);
        let maximized = wp.showCmd == SW_SHOWMAXIMIZED.0 as u32;
        if wp.showCmd == SW_SHOWMINIMIZED.0 as u32 {
            wp.showCmd = SW_RESTORE.0 as u32;
        } else if maximized {
            wp.flags &= !WPF_RESTORETOMAXIMIZED;
            wp.showCmd = SW_RESTORE.0 as u32;
        }
        if !IsWindowVisible(hwnd).as_bool() {
            wp.showCmd = SW_HIDE.0 as u32;
        }
        wp.rcNormalPosition = target;
        wp.flags |= WPF_ASYNCWINDOWPLACEMENT;
        let _ = SetWindowPlacement(hwnd, &wp);
        if maximized {
            wp.showCmd = SW_SHOWMAXIMIZED.0 as u32;
            let _ = SetWindowPlacement(hwnd, &wp);
        }
    }
}

/// 把窗口吸附到若干分区的并集矩形。
pub fn snap_to_zones(hwnd: HWND, zones: &[PixelZone], ids: &[usize]) -> Option<RECT> {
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
    let rect = combined?;
    let adjusted = adjust_rect_for_window(hwnd, rect);
    move_window_to(hwnd, adjusted);
    Some(adjusted)
}

static RESTORE_SIZES: OnceLock<Mutex<HashMap<isize, (i32, i32)>>> = OnceLock::new();

fn restore_map() -> &'static Mutex<HashMap<isize, (i32, i32)>> {
    RESTORE_SIZES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 吸附前记录窗口原始尺寸（每窗口只在首次吸附时记录）。
pub fn save_window_size(hwnd: HWND) {
    let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
    map.entry(hwnd.0 as isize).or_insert_with(|| {
        let r = window_rect(hwnd);
        (r.right - r.left, r.bottom - r.top)
    });
}

pub fn has_saved_size(hwnd: HWND) -> bool {
    let map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
    map.contains_key(&(hwnd.0 as isize))
}

/// 按记录恢复窗口尺寸（保持当前位置不变），并清除记录。
pub fn restore_window_size(hwnd: HWND) {
    let saved = {
        let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&(hwnd.0 as isize))
    };
    if let Some((w, h)) = saved {
        let r = window_rect(hwnd);
        move_window_to(
            hwnd,
            RECT {
                left: r.left,
                top: r.top,
                right: r.left + w,
                bottom: r.top + h,
            },
        );
    }
}

/// 拖拽透明：进入吸附模式时把被拖窗口变成半透明，退出时还原原始扩展样式。
pub fn set_drag_transparency(hwnd: HWND, enable: bool) {
    unsafe {
        if enable {
            let key = hwnd.0 as isize;
            let mut map = transparency_map().lock().unwrap_or_else(|e| e.into_inner());
            if map.contains_key(&key) {
                return;
            }
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            map.insert(key, ex);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as isize);
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 128, LWA_ALPHA);
        } else {
            let saved = {
                let mut map = transparency_map().lock().unwrap_or_else(|e| e.into_inner());
                map.remove(&(hwnd.0 as isize))
            };
            if let Some(ex) = saved {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
            }
        }
    }
}

static TRANSPARENCY: OnceLock<Mutex<HashMap<isize, isize>>> = OnceLock::new();

fn transparency_map() -> &'static Mutex<HashMap<isize, isize>> {
    TRANSPARENCY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 窗口销毁时清除它的尺寸与透明记录（句柄可能被系统复用，留着会污染新窗口）。
pub fn forget_window(hwnd_raw: isize) {
    restore_map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&hwnd_raw);
    transparency_map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&hwnd_raw);
}

#[cfg(test)]
#[path = "window_move_tests.rs"]
mod tests;
