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
use crate::settings_keys::ENABLE_WARNINGS_ELEVATED_APPS;
use crate::store::Store;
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

/// 设置门控：键缺失默认 true（对齐上游 `ShowWarningForElevatedApps` 默认开启）。
fn warnings_enabled_in(store: &Store) -> bool {
    store.get_bool(ENABLE_WARNINGS_ELEVATED_APPS, true)
}

/// 关闭时不弹气泡、也不消耗本会话的一次性提示名额；开启时维持每会话一次。
fn should_warn(warnings_enabled: bool, warned: &AtomicBool) -> bool {
    warnings_enabled && first_warning(warned)
}

fn token_elevated(token: HANDLE) -> bool {
    let mut elevation = TOKEN_ELEVATION::default();
    let mut len = 0u32;
    // SAFETY: 缓冲区是本栈帧的 `TOKEN_ELEVATION`，`len` 初值 0 且容量按结构体真实大小给出，
    // `GetTokenInformation` 只写这一块；`token` 由调用方持有并在用完后 `CloseHandle`。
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
    // SAFETY: `GetCurrentProcess()` 返回的伪句柄不需要关闭；`OpenProcessToken` 得到的真句柄
    // 在本栈帧内 `CloseHandle` 收尾，查询失败时直接返回未提权。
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
    // SAFETY: `hwnd` 可能已销毁，`GetWindowThreadProcessId` 只写本栈帧的 `pid`；进程句柄与
    // 令牌句柄都在本函数内按「打开成功才关」的路径释放，失败分支不留句柄。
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
///
/// # Safety
///
/// 只查一个已知类名的窗口并投递自定义消息；不接管任何句柄，宽串由 `p::wide` 在本栈帧持有。
unsafe fn request_tray_balloon() {
    let class = p::wide("rust-fancyzones-host");
    if let Ok(hwnd) = FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) {
        if !hwnd.0.is_null() {
            let _ = PostMessageW(Some(hwnd), WM_ELEVATION_WARNING, WPARAM(0), LPARAM(0));
        }
    }
}

/// 触发提权拖拽警告前先读取 `enable_warnings_elevated_apps`：关闭时不弹气泡、不记已警告；
/// 开启时每个本体会话最多提示一次。
pub(super) fn warn_once() {
    let enabled = warnings_enabled_in(&Store::load());
    if !should_warn(enabled, &WARNED) {
        return;
    }
    // SAFETY: 见 `request_tray_balloon` 的 `# Safety`——只查窗口 + 投递消息，无句柄所有权转移。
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

    #[test]
    fn warnings_enabled_defaults_true_and_honors_setting() {
        let empty = Store::from_text(r#"{"properties":{}}"#).unwrap();
        assert!(warnings_enabled_in(&empty));
        let off =
            Store::from_text(r#"{"properties":{"enable_warnings_elevated_apps":{"value":false}}}"#)
                .unwrap();
        assert!(!warnings_enabled_in(&off));
        let on =
            Store::from_text(r#"{"properties":{"enable_warnings_elevated_apps":{"value":true}}}"#)
                .unwrap();
        assert!(warnings_enabled_in(&on));
    }

    #[test]
    fn should_warn_disabled_never_consumes_session_flag() {
        let flag = AtomicBool::new(false);
        assert!(!should_warn(false, &flag));
        assert!(!flag.load(Ordering::Acquire));
        assert!(!should_warn(false, &flag));
        assert!(!flag.load(Ordering::Acquire));
        // 允许后再开启时仍保有本会话的一次提示机会
        assert!(should_warn(true, &flag));
        assert!(flag.load(Ordering::Acquire));
        assert!(!should_warn(true, &flag));
    }
}
