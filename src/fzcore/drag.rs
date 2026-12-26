//! 拖拽吸附：响应 WinEvent 的移动/缩放开始/过程/结束事件，
//! 在吸附模式下显示分区覆盖层、高亮光标所在分区，结束时把窗口吸附到该分区。

use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::IsZoomed;

use super::applied::find_for_monitor;
use super::monitor::{self, MonitorGeom};
use super::overlay;
use super::settings::Settings;
use super::state::{self, Assignment};
use super::window;
use super::zones::{self, PixelZone};

struct DragSession {
    hwnd: isize,
    settings: Settings,
    monitor: isize,
    zones: Vec<PixelZone>,
    sensitivity: i32,
    algorithm: i32,
    snapping: bool,
    highlighted: Vec<usize>,
    had_saved: bool,
}

static DRAG: OnceLock<Mutex<Option<DragSession>>> = OnceLock::new();

fn drag() -> &'static Mutex<Option<DragSession>> {
    DRAG.get_or_init(|| Mutex::new(None))
}

fn hwnd_of(raw: isize) -> HWND {
    HWND(raw as *mut std::ffi::c_void)
}

fn zones_for(monitor: &MonitorGeom) -> (Vec<PixelZone>, i32) {
    let layout = state::with(|s| find_for_monitor(&s.applied, monitor));
    let zones = zones::zones_for(monitor, &layout);
    (zones, layout.sensitivity_radius)
}

/// 设置快照字段：`(show_zones_on_all_monitors, make_transparent, restore_size, shift_drag)`。
fn flags(settings: &Settings) -> (bool, bool, bool, bool) {
    (
        settings.show_zones_on_all_monitors,
        settings.make_dragged_window_transparent,
        settings.restore_size,
        settings.shift_drag,
    )
}

fn overlay_algorithm() -> i32 {
    state::with(|s| s.settings.overlapping_algorithm)
}

fn show_overlays(session: &DragSession, monitor: &MonitorGeom) {
    let (all, _, _, _) = flags(&session.settings);
    if all {
        for m in monitor::all() {
            if m.handle == monitor.handle {
                overlay::show_for(&m, &session.zones, &session.highlighted, &session.settings);
            } else {
                let (z, _) = zones_for(&m);
                overlay::show_for(&m, &z, &[], &session.settings);
            }
        }
    } else {
        overlay::show_for(
            monitor,
            &session.zones,
            &session.highlighted,
            &session.settings,
        );
    }
}

fn enter_snapping(session: &mut DragSession, hwnd: HWND, monitor: &MonitorGeom) {
    session.snapping = true;
    session.highlighted.clear();
    let (_, transparent, _, _) = flags(&session.settings);
    if transparent {
        window::set_drag_transparency(hwnd, true);
    }
    show_overlays(session, monitor);
}

fn leave_snapping(session: &mut DragSession, hwnd: HWND) {
    session.snapping = false;
    session.highlighted.clear();
    window::set_drag_transparency(hwnd, false);
    overlay::hide_all();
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
    *drag().lock().unwrap_or_else(|e| e.into_inner()) = Some(session);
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
    let highlight = zones::zone_at(
        &session.zones,
        cursor,
        session.sensitivity,
        session.algorithm,
    )
    .map(|id| vec![id])
    .unwrap_or_default();
    if highlight != session.highlighted {
        session.highlighted = highlight;
        show_overlays(session, &monitor);
    }
}

/// 是否正在拖拽窗口（键盘吸附在拖拽期间不处理）。
pub fn is_active() -> bool {
    drag().lock().unwrap_or_else(|e| e.into_inner()).is_some()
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
            }
        }
        window::set_drag_transparency(hwnd, false);
    } else {
        window::set_drag_transparency(hwnd, false);
        if restore_size && session.had_saved && !unsafe { IsZoomed(hwnd).as_bool() } {
            window::restore_window_size(hwnd);
            state::with(|s| {
                s.snapped.remove(&hwnd_raw);
            });
        }
    }
    overlay::hide_all();
}

/// 被拖窗口在拖拽中被销毁（`EVENT_OBJECT_DESTROY`）：中止吸附并清理。
pub fn on_destroy(hwnd_raw: isize) {
    let mut guard = drag().lock().unwrap_or_else(|e| e.into_inner());
    let matches = matches!(guard.as_ref(), Some(s) if s.hwnd == hwnd_raw);
    if matches {
        *guard = None;
        overlay::hide_all();
    }
}

/// 关闭本体时清理拖拽状态。
pub fn reset() {
    *drag().lock().unwrap_or_else(|e| e.into_inner()) = None;
    overlay::hide_all();
}
