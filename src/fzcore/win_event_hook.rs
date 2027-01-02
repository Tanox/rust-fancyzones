//! WinEvent 钩子的回调侧与分派侧。
//!
//! `WINEVENT_OUTOFCONTEXT` 的回调虽然投递到装钩子的线程，但仍在消息循环里同步执行；
//! 回调里做枚举窗口、建覆盖层、移动窗口这类重活会卡住循环，还会与正在分派的消息互相重入。
//! 因此回调只做「记一笔 + 投递唤醒」，重活统一在 `WM_APP_WIN_EVENT` 的窗口过程里做。

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::atomic_hwnd::AtomicHwnd;
use crate::fzcore::win_event_queue::{self, EventKind};
use crate::fzcore::{drag, new_window};
use crate::wm_app_ids::core::WM_APP_WIN_EVENT;

/// 本体主窗口句柄：回调里只用它投递唤醒消息。
static HOST: AtomicHwnd = AtomicHwnd::new();

/// 记录本体主窗口句柄（启动时调用一次）。
pub(crate) fn set_host(hwnd: HWND) {
    HOST.set(hwnd);
}

/// 清空主窗口句柄与待处理事件（进程退出路径）。
pub(crate) fn clear_host() {
    HOST.clear();
    win_event_queue::clear();
}

/// WinEvent 回调：只把事件记进合并队列，队列由空变非空时投递一次唤醒消息。
///
/// # Safety
///
/// 只由 `SetWinEventHook` 按 `extern "system"` 约定调用。`hook` / `thread` / `time` 三个
/// 参数本函数不用；`hwnd` 可能是已失效窗口，因此先判空、不取窗口内部结构。
pub(super) unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    idobject: i32,
    idchild: i32,
    _thread: u32,
    _time: u32,
) {
    if hwnd.0.is_null() {
        return;
    }
    let kind = match event {
        EVENT_SYSTEM_MOVESIZESTART => EventKind::MoveSizeStart,
        EVENT_SYSTEM_MOVESIZEEND => EventKind::MoveSizeEnd,
        // OBJID_WINDOW = 0：只关心窗口本身（忽略光标/子对象等）
        EVENT_OBJECT_LOCATIONCHANGE if idobject == 0 => EventKind::LocationChange,
        EVENT_OBJECT_DESTROY if idobject == 0 => EventKind::Destroy,
        // 前台窗口变化：跟踪活动显示器与上次聚焦的分区
        EVENT_SYSTEM_FOREGROUND => EventKind::Foreground,
        // 顶层窗口创建：视为新窗口，交给主窗口按设置处理
        EVENT_OBJECT_CREATE if idobject == 0 && idchild == 0 => EventKind::Create,
        _ => return,
    };
    // 只有「队列由空变非空」才需要唤醒；否则主窗口过程已经在处理这批事件
    if win_event_queue::push(kind, hwnd.0 as isize) {
        if let Some(host) = HOST.get_unchecked() {
            let _ = PostMessageW(Some(host), WM_APP_WIN_EVENT, WPARAM(0), LPARAM(0));
        }
    }
}

/// 取走队列里的全部事件并逐个分派（只在本体主窗口过程里执行）。
pub(crate) fn drain_win_events() {
    for (kind, raw) in win_event_queue::drain() {
        match kind {
            EventKind::MoveSizeStart => drag::on_movesize_start(raw),
            EventKind::MoveSizeEnd => drag::on_movesize_end(raw),
            EventKind::LocationChange => drag::on_location_change(raw),
            EventKind::Destroy => drag::on_destroy(raw),
            EventKind::Foreground => {
                new_window::track_foreground(HWND(raw as *mut std::ffi::c_void))
            }
            EventKind::Create => new_window::post_created(raw),
        }
    }
}
