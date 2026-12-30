//! 提权窗口判定：本体未提权时，拖拽以管理员身份运行的窗口不进入吸附，
//! 并通过托盘显示一次性警告气泡（对齐上游 `!is_process_elevated() && IsProcessOfWindowElevated(window)`）。

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetWindowThreadProcessId, PostMessageW,
};

use crate::platform as p;
use crate::tray::WM_ELEVATION_WARNING;

/// 本次本体会话是否已经提示过（对齐上游 `m_warningShown`，每个会话最多一次）。
static WARNED: AtomicBool = AtomicBool::new(false);

/// 是否应放弃吸附：仅当本体未提权而被拖窗口属于提权进程时。
pub(super) fn blocks_drag(current_elevated: bool, window_elevated: bool) -> bool {
    !current_elevated && window_elevated
}

/// 一次性提示开关：首次返回 true，之后均返回 false。
fn first_warning(warned: &AtomicBool) -> bool {
    !warned.swap(true, Ordering::AcqRel)
}

fn token_elevated(token: HANDLE) -> bool {
    let mut elevation = TOKEN_ELEVATION::default();
    let mut len = 0u32;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
    }
    .is_ok();
    ok && elevation.TokenIsElevated != 0
}

/// 当前（本体）进程是否以提权（管理员）身份运行；查询失败视为未提权。
pub(super) fn is_current_process_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let elevated = token_elevated(token);
        let _ = CloseHandle(token);
        elevated
    }
}

/// 窗口所属进程是否已提权；窗口已销毁或打不开进程时视为未提权（对齐上游注释）。
pub(super) fn is_window_elevated(hwnd: HWND) -> bool {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return false;
        }
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut token = HANDLE::default();
        let opened = OpenProcessToken(process, TOKEN_QUERY, &mut token).is_ok();
        let elevated = opened && token_elevated(token);
        if opened {
            let _ = CloseHandle(token);
        }
        let _ = CloseHandle(process);
        elevated
    }
}

/// 拖拽开始时调用：命中「未提权拖提权窗口」返回 true，由调用方放弃吸附并提示。
pub(super) fn should_block_drag(hwnd: HWND) -> bool {
    blocks_drag(is_current_process_elevated(), is_window_elevated(hwnd))
}

/// 请托盘隐藏窗口显示提权窗口警告气泡（托盘未运行时静默忽略）。
unsafe fn request_tray_balloon() {
    let class = p::wide("rust-fancyzones-host");
    if let Ok(hwnd) = FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) {
        if !hwnd.0.is_null() {
            let _ = PostMessageW(Some(hwnd), WM_ELEVATION_WARNING, WPARAM(0), LPARAM(0));
        }
    }
}

/// 每个本体会话最多提示一次。
pub(super) fn warn_once() {
    if !first_warning(&WARNED) {
        return;
    }
    unsafe { request_tray_balloon() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_drag_only_when_current_is_not_elevated() {
        assert!(blocks_drag(false, true));
        assert!(!blocks_drag(false, false));
        assert!(!blocks_drag(true, true));
        assert!(!blocks_drag(true, false));
    }

    #[test]
    fn first_warning_only_fires_once() {
        let flag = AtomicBool::new(false);
        assert!(first_warning(&flag));
        assert!(!first_warning(&flag));
        assert!(!first_warning(&flag));
    }
}
