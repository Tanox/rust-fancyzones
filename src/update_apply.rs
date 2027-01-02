//! 后台下载与安装执行：共享进度状态、启动下载线程与取回结果。

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::update::{self, Stage, UpdateInfo};

use super::{lock, APPLY_OUTCOME, APPLY_RUNNING, HOST_HWND, WM_UPDATE_APPLIED};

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

pub enum ApplyOutcome {
    Restart,
    Cancelled,
    Failed(String),
}

pub(super) fn start_apply(info: UpdateInfo) {
    if APPLY_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(host) = HOST_HWND.get() else {
        APPLY_RUNNING.store(false, Ordering::SeqCst);
        return;
    };
    let shared = Arc::new(ApplyShared::new(info.release.version.to_string()));
    if !crate::update_progress::open(host, shared.clone()) {
        fail_start(host, "无法打开更新进度窗口，请稍后重试");
        return;
    }
    std::thread::spawn(move || {
        let outcome = run_apply(&info, &shared);
        *lock(&APPLY_OUTCOME) = Some(outcome);
        shared.done.store(true, Ordering::SeqCst);
    });
}

/// 进度窗口创建失败时归还运行状态并向托盘投递失败结果，避免静默无反馈。
fn fail_start(host: HWND, reason: &str) {
    *lock(&APPLY_OUTCOME) = Some(ApplyOutcome::Failed(reason.into()));
    APPLY_RUNNING.store(false, Ordering::SeqCst);
    // SAFETY: `host` 是托盘主窗口句柄，异步投递不接管所有权；窗口已销毁时失败被忽略
    // （此时也没有界面需要刷新）。
    unsafe {
        let _ = PostMessageW(Some(host), WM_UPDATE_APPLIED, WPARAM(0), LPARAM(0));
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_applied_returns_failure_and_resets_running_flag() {
        APPLY_RUNNING.store(true, Ordering::SeqCst);
        *lock(&APPLY_OUTCOME) = Some(ApplyOutcome::Failed("无法打开更新进度窗口".into()));
        assert!(matches!(
            handle_applied(),
            ApplyOutcome::Failed(msg) if msg.contains("更新进度窗口")
        ));
        assert!(!APPLY_RUNNING.load(Ordering::SeqCst));
        assert!(lock(&APPLY_OUTCOME).is_none());
    }
}
