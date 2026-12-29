//! 窗口状态表：吸附前的原始尺寸记录与拖拽半透明样式的保存/还原。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{move_window_to, window_rect};

static RESTORE_SIZES: OnceLock<Mutex<HashMap<isize, RECT>>> = OnceLock::new();

fn restore_map() -> &'static Mutex<HashMap<isize, RECT>> {
    RESTORE_SIZES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 吸附前记录窗口原始位置与尺寸（每窗口只在首次吸附时记录）。
pub fn save_window_size(hwnd: HWND) {
    let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
    map.entry(hwnd.0 as isize)
        .or_insert_with(|| window_rect(hwnd));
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
    if let Some(saved) = saved {
        let r = window_rect(hwnd);
        move_window_to(
            hwnd,
            RECT {
                left: r.left,
                top: r.top,
                right: r.left + (saved.right - saved.left),
                bottom: r.top + (saved.bottom - saved.top),
            },
        );
    }
}

/// 按记录恢复窗口原始位置与尺寸（键盘路径 `restoreSize`），并清除记录。
pub fn restore_window_rect(hwnd: HWND) {
    let saved = {
        let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&(hwnd.0 as isize))
    };
    if let Some(rect) = saved {
        move_window_to(hwnd, rect);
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

pub(super) fn transparency_map() -> &'static Mutex<HashMap<isize, isize>> {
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
