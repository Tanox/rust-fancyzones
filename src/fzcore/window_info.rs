//! 窗口判定：可处理判定（对齐本体 `FancyZonesWindowProcessing`）、进程名排除。

use std::ffi::c_void;

use windows::core::PWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::settings::Settings;

const EXCLUDED_CLASSES: [&str; 10] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "MultitaskingViewFrame",
    "ForegroundStaging",
    "rust-fancyzones-zones-overlay",
    // 对齐上游 `is_system_window` / `IsExcludedByDefault`
    "SysListView32",
    "MsoSplash",
];

/// 上游 `IsExcludedByDefault` 里按应用名默认排除的列表（大写与文件名比较）。
const DEFAULT_EXCLUDED_APPS: [&str; 3] = [
    "POWERTOYS.FANCYZONESEDITOR.EXE",
    "WINDOWS.UI.COREWINDOW",
    "SEARCHUI.EXE",
];

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len])
}

fn window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len])
}

/// 窗口所属进程的完整可执行路径（空串表示无法获取，如提权进程）。
pub fn process_path(hwnd: HWND) -> String {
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
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

fn exe_name_of(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or("").to_string()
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

/// 窗口是否可被 rust-fancyzones 吸附（手动拖拽 / 键盘吸附共用）。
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
        // 允许弹出式窗口吸附（fancyzones_allowPopupWindowSnap）时放行 popup 过滤
        if is_popup && !settings.allow_popup_window_snap && !(thick && (caption || buttons)) {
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
        // 对齐上游 `IsExcludedByDefault`：桌面/外壳窗口与系统应用目录（SystemApps）
        if hwnd == GetDesktopWindow() || hwnd == GetShellWindow() {
            return false;
        }
        let path = process_path(hwnd);
        if path.to_ascii_uppercase().contains("SYSTEMAPPS") {
            return false;
        }
        let exe = exe_name_of(&path);
        if !exe.is_empty() {
            let upper = exe.to_ascii_uppercase();
            if DEFAULT_EXCLUDED_APPS.contains(&upper.as_str()) {
                return false;
            }
            if settings.is_excluded(&exe) {
                return false;
            }
        }
        // 上游 `check_excluded_app` 回退：窗口标题包含排除项也算排除
        if settings.is_excluded_by_title(&window_title(hwnd)) {
            return false;
        }
    }
    crate::fzcore::desktop::is_window_on_current(hwnd)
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

/// 左/右 Ctrl 是否按下（拖拽中按住 Ctrl 多选分区）。
pub fn ctrl_pressed() -> bool {
    unsafe {
        (GetAsyncKeyState(0x11) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(0xA2) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(0xA3) as u16 & 0x8000) != 0
    }
}

/// 覆盖层窗口类名判断（避免把覆盖层当成被拖窗口）。
pub fn is_overlay(hwnd: HWND) -> bool {
    class_name(hwnd) == "rust-fancyzones-zones-overlay"
}
