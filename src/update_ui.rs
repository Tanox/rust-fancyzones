//! 应用内更新交互（Windows）：后台检查、确认弹窗、进度窗口联动与结果分发。
//! 结果统一以自定义消息投递给托盘隐藏窗口处理（`WM_UPDATE_CHECKED` / `WM_UPDATE_APPLIED`）。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::update::{self, CheckResult, Stage, UpdateInfo, Version};

pub const WM_UPDATE_CHECKED: u32 = WM_APP + 21;
pub const WM_UPDATE_APPLIED: u32 = WM_APP + 22;

/// 进度窗口与后台下载线程之间共享的进度状态。
pub struct ApplyShared {
    pub version: String,
    pub phase: AtomicU8,
    pub downloaded: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
    pub done: AtomicBool,
}

impl ApplyShared {
    fn new(version: String) -> Self {
        Self {
            version,
            phase: AtomicU8::new(1),
            downloaded: AtomicU64::new(0),
            total: AtomicU64::new(0),
            cancel: AtomicBool::new(false),
            done: AtomicBool::new(false),
        }
    }
}

pub enum CheckUiAction {
    None,
    Balloon { title: String, body: String },
}

pub enum ApplyOutcome {
    Restart,
    Cancelled,
    Failed(String),
}

enum CheckOutcome {
    UpToDate { current: String },
    Available(Box<UpdateInfo>),
    Failed(String),
}

static HOST_HWND: AtomicIsize = AtomicIsize::new(0);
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
    HOST_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
}

fn owner() -> Option<HWND> {
    let fg = unsafe { GetForegroundWindow() };
    if !fg.0.is_null() {
        return Some(fg);
    }
    let host = HOST_HWND.load(Ordering::SeqCst);
    if host != 0 {
        Some(HWND(host as *mut c_void))
    } else {
        None
    }
}

/// 启动后台检查；`auto` 为 true 时只在不打扰用户的情况下通过气泡提示新版本。
pub fn request_check(auto: bool) {
    if CHECK_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let host = HOST_HWND.load(Ordering::SeqCst);
    if host == 0 {
        CHECK_RUNNING.store(false, Ordering::SeqCst);
        return;
    }
    CHECK_AUTO.store(auto, Ordering::SeqCst);
    std::thread::spawn(move || {
        let outcome = match update::check() {
            Ok(CheckResult::UpToDate { current }) => CheckOutcome::UpToDate {
                current: current.to_string(),
            },
            Ok(CheckResult::Available(info)) => CheckOutcome::Available(info),
            Err(err) => CheckOutcome::Failed(err),
        };
        *lock(&CHECK_RESULT) = Some(outcome);
        CHECK_RUNNING.store(false, Ordering::SeqCst);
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
        CheckOutcome::UpToDate { current } => {
            if !auto {
                let text = i18n::tf("update_up_to_date", &[&current]);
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
                let answer = p::msg(
                    owner(),
                    &text,
                    i18n::t("update_found_title"),
                    MB_YESNO | MB_ICONQUESTION,
                );
                if answer == IDYES {
                    start_apply(*info);
                }
                CheckUiAction::None
            }
        }
    }
}

fn start_apply(info: UpdateInfo) {
    if APPLY_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let host_value = HOST_HWND.load(Ordering::SeqCst);
    if host_value == 0 {
        APPLY_RUNNING.store(false, Ordering::SeqCst);
        return;
    }
    let shared = Arc::new(ApplyShared::new(info.release.version.to_string()));
    let host = HWND(host_value as *mut c_void);
    if !crate::update_progress::open(host, shared.clone()) {
        APPLY_RUNNING.store(false, Ordering::SeqCst);
        return;
    }
    std::thread::spawn(move || {
        let outcome = run_apply(&info, &shared);
        *lock(&APPLY_OUTCOME) = Some(outcome);
        shared.done.store(true, Ordering::SeqCst);
    });
}

fn run_apply(info: &UpdateInfo, shared: &Arc<ApplyShared>) -> ApplyOutcome {
    let workdir = update::new_workdir();
    let mut progress = |stage: Stage, done: u64, total: u64| -> bool {
        if shared.cancel.load(Ordering::SeqCst) {
            return false;
        }
        shared.phase.store(stage as u8, Ordering::SeqCst);
        if stage == Stage::Download {
            shared.downloaded.store(done, Ordering::SeqCst);
            shared.total.store(total, Ordering::SeqCst);
        }
        true
    };
    let extracted = match update::prepare(info, &workdir, &mut progress) {
        Ok(path) => path,
        Err(err) if err == update::CANCELLED => {
            let _ = std::fs::remove_dir_all(&workdir);
            return ApplyOutcome::Cancelled;
        }
        Err(err) => {
            let _ = std::fs::remove_dir_all(&workdir);
            return ApplyOutcome::Failed(err);
        }
    };
    if shared.cancel.load(Ordering::SeqCst) {
        let _ = std::fs::remove_dir_all(&workdir);
        return ApplyOutcome::Cancelled;
    }
    shared.phase.store(4, Ordering::SeqCst);
    match update::install_win::apply(info, &extracted, &workdir) {
        Ok(()) => ApplyOutcome::Restart,
        Err(err) => {
            let _ = std::fs::remove_dir_all(&workdir);
            ApplyOutcome::Failed(err)
        }
    }
}

/// 主线程取走下载/安装结果。
pub fn handle_applied() -> ApplyOutcome {
    let outcome = lock(&APPLY_OUTCOME)
        .take()
        .unwrap_or_else(|| ApplyOutcome::Failed("未知错误".into()));
    APPLY_RUNNING.store(false, Ordering::SeqCst);
    outcome
}
