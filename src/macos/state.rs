//! macOS 原生界面共享状态：窗口/控件指针（以 usize 保存，避免裸指针的 Send 约束）、
//! 布局与显示器快照。AppKit 回调都在主线程执行。

use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::backend::DisplayInfo;
use crate::layouts::LayoutView;

#[derive(Default)]
pub struct UiState {
    pub window: Option<usize>,
    pub status_label: Option<usize>,
    pub delegate: Option<usize>,
    pub toggles: Vec<(String, usize)>,
    pub opacity_field: Option<usize>,
    pub color_field: Option<usize>,
    pub excluded_field: Option<usize>,
    pub layout_popup: Option<usize>,
    pub display_popup: Option<usize>,
    pub layouts: Vec<LayoutView>,
    pub displays: Vec<DisplayInfo>,
}

static STATE: OnceLock<Mutex<UiState>> = OnceLock::new();

/// 取全局界面状态锁（忽略 poison：回调里出错不应让面板永久不可用）。
pub fn lock_state() -> MutexGuard<'static, UiState> {
    STATE
        .get_or_init(|| Mutex::new(UiState::default()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
