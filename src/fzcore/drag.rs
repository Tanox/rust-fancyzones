//! 拖拽吸附：响应 WinEvent 的移动/缩放开始/过程/结束事件，
//! 在吸附模式下显示分区覆盖层、高亮光标所在分区，结束时把窗口吸附到该分区。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::UI::WindowsAndMessaging::IsZoomed;

use super::monitor;
use super::new_window;
use super::overlay;
use super::state::{self, Assignment};
use super::window;
use super::window_corner;

#[path = "drag_snap.rs"]
mod drag_snap;
use drag_snap::{
    enter_snapping, flags, hwnd_of, leave_snapping, overlay_algorithm, show_overlays_data,
    zones_for, DragSession,
};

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

/// `EVENT_SYSTEM_MOVESIZESTART`：开始拖拽 / 缩放窗口。
pub fn on_movesize_start(hwnd_raw: isize) {
    let hwnd = hwnd_of(hwnd_raw);
    if window::is_overlay(hwnd) {
        return;
    }
    let settings = state::with(|s| s.settings.clone());
    if !window::is_processable(hwnd, &settings) {
        return;
    }
    let cursor = window::cursor_pos();
    let Some(monitor) = monitor::of_point(cursor).or_else(|| monitor::of_window(hwnd)) else {
        return;
    };
    let (zones, sensitivity) = zones_for(&monitor);
    if zones.is_empty() {
        return;
    }
    let had_saved = window::has_saved_size(hwnd);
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
    };
    let active = !session.settings.shift_drag || window::shift_pressed();
    if active {
        enter_snapping(&mut session, hwnd, &monitor);
    }
    set_session(Some(session));
}

/// `EVENT_OBJECT_LOCATIONCHANGE`：拖拽过程，更新高亮分区。
pub fn on_location_change(hwnd_raw: isize) {
    let mut guard = drag().lock().unwrap_or_else(|e| e.into_inner());
    let Some(session) = guard.as_mut() else {
        return;
    };
    if session.hwnd != hwnd_raw {
        return;
    }
    let hwnd = hwnd_of(hwnd_raw);
    let cursor = window::cursor_pos();
    let Some(monitor) = monitor::of_point(cursor) else {
        return;
    };
    let (_, _, _, shift_drag) = flags(&session.settings);
    let want_snapping = !shift_drag || window::shift_pressed();
    if want_snapping && !session.snapping {
        enter_snapping(session, hwnd, &monitor);
    } else if !want_snapping && session.snapping {
        leave_snapping(session, hwnd);
    }
    if !session.snapping {
        return;
    }
    if monitor.handle != session.monitor {
        let old_monitor = session.monitor;
        session.monitor = monitor.handle;
        let (zones, sensitivity) = zones_for(&monitor);
        session.zones = zones;
        session.sensitivity = sensitivity;
        let (all, _, _, _) = flags(&session.settings);
        if !all {
            overlay::hide_for(old_monitor);
        }
    }
    let highlight = super::zones::zone_at(
        &session.zones,
        cursor,
        session.sensitivity,
        session.algorithm,
    )
    .map(|id| vec![id])
    .unwrap_or_default();
    if highlight != session.highlighted {
        session.highlighted = highlight;
        // 持锁期间只更新数据，释放锁后再做覆盖层 GDI 绘制与显示器枚举
        let zones = session.zones.clone();
        let highlighted = session.highlighted.clone();
        let settings = session.settings.clone();
        drop(guard);
        show_overlays_data(&monitor, &zones, &highlighted, &settings);
    }
}

/// 是否正在拖拽窗口（键盘吸附在拖拽期间不处理）。
pub fn is_active() -> bool {
    DRAG_ACTIVE.load(Ordering::Acquire)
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
    DRAG_ACTIVE.store(false, Ordering::Release);
    let hwnd = hwnd_of(hwnd_raw);
    let (_, _, restore_size, _) = flags(&session.settings);
    if session.snapping {
        let maximized = unsafe { IsZoomed(hwnd).as_bool() };
        if !maximized && !session.highlighted.is_empty() {
            window::save_window_size(hwnd);
            if window::snap_to_zones(hwnd, &session.zones, &session.highlighted).is_some() {
                let assignment = Assignment {
                    monitor: session.monitor,
                    zones: session.highlighted.clone(),
                };
                state::with(|s| {
                    s.snapped.insert(hwnd_raw, assignment);
                });
                // 记下最近吸附的分区，供「新窗口回到上次分区」使用
                let last = state::with(|s| s.snapped.get(&hwnd_raw).cloned());
                if let Some(last) = last {
                    new_window::remember_zone(last);
                }
                // 吸附后按设置取消窗口圆角
                window_corner::apply(hwnd, session.settings.disable_round_corners);
            }
        } else if !maximized {
            // 落在分区外：清除吸附记录，按 restore_size 恢复原始尺寸
            state::with(|s| {
                s.snapped.remove(&hwnd_raw);
            });
            if restore_size && session.had_saved {
                window::restore_window_size(hwnd);
            }
        }
        window::set_drag_transparency(hwnd, false);
    } else {
        window::set_drag_transparency(hwnd, false);
        state::with(|s| {
            s.snapped.remove(&hwnd_raw);
        });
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
        DRAG_ACTIVE.store(false, Ordering::Release);
        overlay::hide_all();
    }
}

/// 关闭本体时清理拖拽状态。
pub fn reset() {
    drag_snap::reset_session();
    DRAG_ACTIVE.store(false, Ordering::Release);
    overlay::hide_all();
}
