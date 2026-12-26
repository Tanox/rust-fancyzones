//! 窗口判定与移动：可处理判定（对齐本体 `FancyZonesWindowProcessing`）、
//! 进程名排除、DWM 边框修正后的位置设置、拖拽恢复尺寸。

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use windows::core::PWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::settings::Settings;
use super::zones::PixelZone;

const EXCLUDED_CLASSES: [&str; 8] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "MultitaskingViewFrame",
    "ForegroundStaging",
    "FancyZones_ZonesOverlay",
];

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len])
}

fn process_exe_name(hwnd: HWND) -> String {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return String::new();
        }
        // 提权进程可能打不开，打不开就当不在排除列表
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        full.rsplit(['\\', '/']).next().unwrap_or("").to_string()
    }
}

pub fn is_cloaked(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32;
        let ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok();
        ok && cloaked != 0
    }
}

/// 窗口是否可被 FancyZones 吸附（手动拖拽 / 键盘吸附共用）。
pub fn is_processable(hwnd: HWND, settings: &Settings) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool()
            || !IsWindowVisible(hwnd).as_bool()
            || IsIconic(hwnd).as_bool()
        {
            return false;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let exstyle = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if exstyle & WS_EX_TOOLWINDOW.0 != 0 {
            return false;
        }
        if style & WS_VISIBLE.0 == 0 {
            return false;
        }
        if GetAncestor(hwnd, GA_ROOT) != hwnd {
            return false;
        }
        let is_popup = style & WS_POPUP.0 != 0;
        let thick = style & WS_THICKFRAME.0 != 0;
        let caption = style & WS_CAPTION.0 == WS_CAPTION.0;
        let buttons = style & (WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0) != 0;
        if is_popup && !(thick && (caption || buttons)) {
            return false;
        }
        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if !owner.0.is_null()
                && IsWindowVisible(owner).as_bool()
                && !settings.allow_child_window_snap
            {
                return false;
            }
        }
        if EXCLUDED_CLASSES
            .iter()
            .any(|name| class_name(hwnd) == *name)
        {
            return false;
        }
        if is_cloaked(hwnd) {
            return false;
        }
        let exe = process_exe_name(hwnd);
        if !exe.is_empty() && settings.is_excluded(&exe) {
            return false;
        }
    }
    true
}

pub fn cursor_pos() -> POINT {
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    pt
}

pub fn shift_pressed() -> bool {
    unsafe { (GetAsyncKeyState(0x10) as u16 & 0x8000) != 0 }
}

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

pub fn window_class(hwnd: HWND) -> String {
    class_name(hwnd)
}

/// 覆盖层窗口类名判断（避免把覆盖层当成被拖窗口）。
pub fn is_overlay(hwnd: HWND) -> bool {
    class_name(hwnd) == "FancyZones_ZonesOverlay"
}
