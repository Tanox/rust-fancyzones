//! 后台下载与安装执行：共享进度状态、启动下载线程与取回结果。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use windows::Win32::Foundation::HWND;

use crate::update::{self, Stage, UpdateInfo};

use super::{lock, APPLY_OUTCOME, APPLY_RUNNING, HOST_HWND};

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
