//! 拖拽吸附：响应 WinEvent 的移动/缩放开始/过程/结束事件，
//! 在吸附模式下显示分区覆盖层、高亮光标所在分区，结束时把窗口吸附到该分区。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::IsZoomed;

use super::monitor;
use super::new_window;
use super::overlay;
use super::state;
use super::window;
use super::window_corner;

#[path = "drag_snap.rs"]
mod drag_snap;
#[path = "drag_tabs.rs"]
mod drag_tabs;
use drag_snap::{
    enter_snapping, flags, hwnd_of, overlay_algorithm, snapping_state, zones_for, DragSession,
};

#[path = "drag_move.rs"]
mod drag_move;
pub use drag_move::on_location_change;

#[path = "drag_mouse.rs"]
mod drag_mouse;
#[path = "drag_wheel.rs"]
mod drag_wheel;
pub(crate) use drag_mouse::WM_APP_DRAG_MOUSE;
pub(crate) use drag_wheel::refresh_after_switch;

static DRAG: OnceLock<Mutex<Option<DragSession>>> = OnceLock::new();
/// 无锁拖拽激活标记：键盘钩子与主线程判定时不接触 `DRAG` 锁。
static DRAG_ACTIVE: AtomicBool = AtomicBool::new(false);

fn drag() -> &'static Mutex<Option<DragSession>> {
    DRAG.get_or_init(|| Mutex::new(None))
}

fn set_session(session: Option<DragSession>) {
    let active = session.is_some();
    *drag().lock().unwrap_or_else(|e| e.into_inner()) = session;
    DRAG_ACTIVE.store(active, Ordering::Release);
}

/// 记录本体主窗口句柄（鼠标钩子异步投递事件用）。
pub fn set_host(hwnd: HWND) {
    drag_mouse::set_target(hwnd);
}

/// 主消息循环处理鼠标钩子投递的事件。
pub fn on_mouse_message(kind: usize) {
    drag_mouse::on_message(kind);
}

/// `EVENT_SYSTEM_MOVESIZESTART`：开始拖拽 / 缩放窗口。
pub fn on_movesize_start(hwnd_raw: isize) {
    let hwnd = hwnd_of(hwnd_raw);
    let settings = state::with(|s| s.settings.clone());
    if !drag_snap::can_start(hwnd, &settings) {
        return;
    }
    let cursor = window::cursor_pos();
    // 跨显示器分区时按合成工作区处理（对齐上游 MoveSizeStart 把 monitor 置空取合并工作区）
    let Some(monitor) = crate::fzcore::viewport::for_point(cursor)
        .or_else(|| crate::fzcore::viewport::for_window(hwnd))
    else {
        return;
    };
    let (zones, sensitivity) = zones_for(&monitor);
    if zones.is_empty() {
        return;
    }
    let had_saved = window::has_saved_size(hwnd);
    let cycle_ids = drag_wheel::current_cycle_ids();
    let mut session = DragSession {
        hwnd: hwnd_raw,
        settings,
        monitor: monitor.handle,
        zones,
        sensitivity,
        algorithm: overlay_algorithm(),
        snapping: false,
        highlighted: Vec::new(),
        had_saved,
        secondary: false,
        middle: false,
        initial_highlight: Vec::new(),
        cycle_ids,
        tabs: drag_tabs::capture(hwnd),
    };
    let active = snapping_state(session.settings.shift_drag, window::shift_pressed(), false);
    let need_mouse_hook = session.settings.mouse_switch
        || session.settings.mouse_wheel_layout_switch
        || session.settings.mouse_middle_click_spanning_multiple_zones;
    if active {
        enter_snapping(&mut session, hwnd, &monitor);
    }
    set_session(Some(session));
    if need_mouse_hook {
        drag_mouse::enable(true);
    }
}

/// 是否正在拖拽窗口（键盘吸附在拖拽期间不处理）。
pub fn is_active() -> bool {
    DRAG_ACTIVE.load(Ordering::Acquire)
}
/// 主消息循环里重算拖拽高亮（光标未移动时由修饰键/鼠标状态变化触发）。
pub(super) fn refresh_highlight() {
    drag_move::refresh();
}
/// 键盘钩子回调里请求主线程重算（拖拽期间 Shift 按下/松开）。
pub(super) fn notify_modifier_change() {
    drag_mouse::request_refresh();
}
/// `EVENT_SYSTEM_MOVESIZEEND`：结束拖拽，命中分区则吸附。
pub fn on_movesize_end(hwnd_raw: isize) {
    let session = {
        let mut guard = drag().lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(s) if s.hwnd == hwnd_raw => guard.take(),
            _ => None,
        }
    };
    let Some(session) = session else {
        return;
    };
    drag_mouse::disable();
    DRAG_ACTIVE.store(false, Ordering::Release);
    let hwnd = hwnd_of(hwnd_raw);
    let (_, _, restore_size, _) = flags(&session.settings);
    if session.snapping {
        // 合并回原窗口的 Chromium 标签页（或已销毁窗口）与最大化窗口都放弃吸附
        let aborted = drag_tabs::merged_back(&session.tabs, hwnd);
        let maximized = aborted || unsafe { IsZoomed(hwnd).as_bool() };
        if !maximized && !session.highlighted.is_empty() {
            window::save_window_size(hwnd);
            if window::snap_to_zones(hwnd, &session.zones, &session.highlighted).is_some() {
                super::window_props::assign(hwnd, session.monitor, &session.highlighted);
                // 记下最近吸附的分区，供「新窗口回到上次分区」使用
                let last = state::with(|s| s.snapped.get(&hwnd_raw).cloned());
                if let Some(last) = last {
                    new_window::remember_zone(last);
                }
                // 按应用记录上次吸附分区（app-zone-history.json）
                super::app_history::remember_for(hwnd, session.monitor, &session.highlighted);
                // 吸附后按设置取消窗口圆角
                window_corner::apply(hwnd, session.settings.disable_round_corners);
            }
        } else if !maximized {
            // 落在分区外：清除按应用历史与吸附记录，按 restore_size 恢复原始尺寸
            // （先清历史再清窗口属性，对齐上游 `WorkArea::Unsnap` 顺序）
            super::app_history::remove_for(hwnd, session.monitor);
            super::window_props::clear(hwnd);
            // 解除吸附：还原窗口原有的圆角偏好（对齐上游 `WorkArea::Unsnap`）
            window_corner::restore(hwnd);
            if restore_size && session.had_saved {
                window::restore_window_size(hwnd);
            }
        }
        window::set_drag_transparency(hwnd, false);
    } else {
        window::set_drag_transparency(hwnd, false);
        super::app_history::remove_for(hwnd, session.monitor);
        super::window_props::clear(hwnd);
        window_corner::restore(hwnd);
        if restore_size && session.had_saved && !unsafe { IsZoomed(hwnd).as_bool() } {
            window::restore_window_size(hwnd);
        }
    }
    overlay::hide_all();
}

/// 被拖窗口在拖拽中被销毁（`EVENT_OBJECT_DESTROY`）：中止吸附并清理。
pub fn on_destroy(hwnd_raw: isize) {
    // 无条件清理该句柄的全局记录：系统会复用 HWND，残留记录会污染新窗口
    window::forget_window(hwnd_raw);
    state::with(|s| {
        s.snapped.remove(&hwnd_raw);
    });
    if drag_snap::clear_session(hwnd_raw) {
        drag_mouse::disable();
        DRAG_ACTIVE.store(false, Ordering::Release);
        overlay::hide_all();
    }
}

/// 关闭本体时清理拖拽状态。
pub fn reset() {
    drag_mouse::disable();
    drag_snap::reset_session();
    DRAG_ACTIVE.store(false, Ordering::Release);
    overlay::hide_all();
}
