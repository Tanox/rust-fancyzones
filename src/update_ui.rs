//! 应用内更新交互（Windows）：后台检查、确认弹窗、进度窗口联动与结果分发。
//! 结果统一以自定义消息投递给托盘隐藏窗口处理（`WM_UPDATE_CHECKED` / `WM_UPDATE_APPLIED`）。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::atomic_hwnd::AtomicHwnd;
use crate::i18n;
use crate::platform as p;
use crate::update::{self, CheckResult, UpdateInfo, Version};

pub use crate::wm_app_ids::tray::{WM_UPDATE_APPLIED, WM_UPDATE_CHECKED};

#[path = "update_apply.rs"]
mod update_apply;
use update_apply::start_apply;
pub use update_apply::{handle_applied, ApplyOutcome, ApplyShared};

pub enum CheckUiAction {
    None,
    Balloon { title: String, body: String },
}

enum CheckOutcome {
    UpToDate {
        current: Version,
        remote: Option<Version>,
    },
    Available(Box<UpdateInfo>),
    Failed(String),
}

/// 远端版本说明：低于当前版本时明确提示「尚未发布新版」，避免误以为远端有更新。
fn remote_hint(current: &Version, remote: Option<Version>) -> String {
    match remote {
        Some(r) if r < *current => i18n::tf("update_remote_older", &[&r.to_string()]),
        Some(r) => i18n::tf("update_remote_newer", &[&r.to_string()]),
        None => String::new(),
    }
}

static HOST_HWND: AtomicHwnd = AtomicHwnd::new();
static CHECK_RUNNING: AtomicBool = AtomicBool::new(false);
static CHECK_AUTO: AtomicBool = AtomicBool::new(false);
static APPLY_RUNNING: AtomicBool = AtomicBool::new(false);
static CHECK_RESULT: Mutex<Option<CheckOutcome>> = Mutex::new(None);
static APPLY_OUTCOME: Mutex<Option<ApplyOutcome>> = Mutex::new(None);

/// 互斥量中毒（线程 panic）时取回内部数据继续运行：release 为 panic=abort，容错优先。
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn set_host(hwnd: HWND) {
    HOST_HWND.set(hwnd);
}

fn owner() -> Option<HWND> {
    // SAFETY: 无入参的纯查询，返回前台窗口句柄；失败返回 NULL，下面按「没有所有者」处理。
    let fg = unsafe { GetForegroundWindow() };
    if !fg.0.is_null() {
        return Some(fg);
    }
    HOST_HWND.get()
}

/// 启动后台检查；`auto` 为 true 时只在不打扰用户的情况下通过气泡提示新版本。
pub fn request_check(auto: bool) {
    if CHECK_RUNNING.swap(true, Ordering::SeqCst) {
        // 自动检查进行中时用户手动点击「检查更新」：升级为手动口径，结束后弹确认框而非只弹气泡
        if !auto {
            CHECK_AUTO.store(false, Ordering::SeqCst);
        }
        return;
    }
    let Some(host) = HOST_HWND.get().map(|h| h.0 as isize) else {
        CHECK_RUNNING.store(false, Ordering::SeqCst);
        return;
    };
    CHECK_AUTO.store(auto, Ordering::SeqCst);
    std::thread::spawn(move || {
        let outcome = match update::check() {
            Ok(CheckResult::UpToDate { current, remote }) => {
                CheckOutcome::UpToDate { current, remote }
            }
            Ok(CheckResult::Available(info)) => CheckOutcome::Available(info),
            Err(err) => CheckOutcome::Failed(err),
        };
        *lock(&CHECK_RESULT) = Some(outcome);
        CHECK_RUNNING.store(false, Ordering::SeqCst);
        // SAFETY: `host` 是后台线程里保存的窗口句柄值，只作整数转回；`PostMessageW` 投递后即返回，不接管任何指针。
        unsafe {
            let _ = PostMessageW(
                Some(HWND(host as *mut c_void)),
                WM_UPDATE_CHECKED,
                WPARAM(0),
                LPARAM(0),
            );
        }
    });
}

/// 主线程处理检查结果：自动检查只返回气泡内容；手动检查弹窗确认后开始下载更新。
pub fn handle_checked() -> CheckUiAction {
    let auto = CHECK_AUTO.load(Ordering::SeqCst);
    let Some(outcome) = lock(&CHECK_RESULT).take() else {
        return CheckUiAction::None;
    };
    match outcome {
        CheckOutcome::UpToDate { current, remote } => {
            if !auto {
                let hint = remote_hint(&current, remote);
                let text = format!(
                    "{}{hint}",
                    i18n::tf("update_up_to_date", &[&current.to_string()])
                );
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    owner(),
                    &text,
                    i18n::t("update_title"),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            CheckUiAction::None
        }
        CheckOutcome::Failed(err) => {
            if !auto {
                let text = i18n::tf("update_check_failed", &[&err]);
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    owner(),
                    &text,
                    i18n::t("update_title"),
                    MB_OK | MB_ICONWARNING,
                );
            }
            CheckUiAction::None
        }
        CheckOutcome::Available(info) => {
            if auto {
                let version = info.release.version.to_string();
                let title = i18n::tf("update_auto_title", &[&version]);
                let body = i18n::tf("update_auto_body", &[&Version::current().to_string()]);
                CheckUiAction::Balloon { title, body }
            } else {
                let current = Version::current().to_string();
                let version = info.release.version.to_string();
                let text = i18n::tf("update_found_ask", &[&version, &current]);
                let answer = {
                    let _guard = crate::reentry::ModalGuard::enter();
                    p::msg(
                        owner(),
                        &text,
                        i18n::t("update_found_title"),
                        MB_YESNO | MB_ICONQUESTION,
                    )
                };
                if answer == IDYES {
                    start_apply(*info);
                }
                CheckUiAction::None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ver(text: &str) -> Version {
        Version::parse(text).expect("合法版本号")
    }

    #[test]
    fn remote_hint_distinguishes_older_and_equal_remote() {
        assert_eq!(
            remote_hint(&ver("2.0.127"), Some(ver("2.0.80"))),
            i18n::tf("update_remote_older", &["2.0.80"])
        );
        assert_eq!(
            remote_hint(&ver("2.0.127"), Some(ver("2.0.127"))),
            i18n::tf("update_remote_newer", &["2.0.127"])
        );
        assert_eq!(remote_hint(&ver("2.0.127"), None), "");
    }
}
