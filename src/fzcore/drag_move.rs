//! 拖拽过程的覆盖层高亮更新（`EVENT_OBJECT_LOCATIONCHANGE` 与鼠标状态刷新）。

use super::drag_snap::{
    enter_snapping, flags, hwnd_of, leave_snapping, show_overlays_data, snapping_state, zones_for,
    DragSession,
};
use super::{monitor, overlay, window};
use crate::fzcore::settings::Settings;
use crate::fzcore::zones::{self, PixelZone};

/// 拖拽会话所属窗口的 `EVENT_OBJECT_LOCATIONCHANGE`：按光标位置与按键状态刷新高亮。
pub fn on_location_change(hwnd_raw: isize) {
    let paint = {
        let mut guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
        let Some(session) = guard.as_mut() else {
            return;
        };
        if session.hwnd != hwnd_raw {
            return;
        }
        update(session, false)
    };
    paint_now(paint);
}

/// 鼠标按键或布局切换后强制重算并重画高亮（光标可能没有移动）。
pub fn refresh() {
    let paint = {
        let mut guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_mut() {
            Some(session) => update(session, true),
            None => None,
        }
    };
    paint_now(paint);
}

fn paint_now(paint: Option<(monitor::MonitorGeom, Vec<PixelZone>, Vec<usize>, Settings)>) {
    if let Some((monitor, zones, highlighted, settings)) = paint {
        show_overlays_data(&monitor, &zones, &highlighted, &settings);
    }
}

/// 刷新会话状态；需要重画覆盖层时返回绘制数据（调用方在释放拖拽锁后再绘制）。
fn update(
    session: &mut DragSession,
    force: bool,
) -> Option<(monitor::MonitorGeom, Vec<PixelZone>, Vec<usize>, Settings)> {
    let hwnd = hwnd_of(session.hwnd);
    let cursor = window::cursor_pos();
    let monitor = monitor::of_point(cursor)?;
    let (_, _, _, shift_drag) = flags(&session.settings);
    let want_snapping = snapping_state(shift_drag, window::shift_pressed(), session.secondary);
    if want_snapping && !session.snapping {
        enter_snapping(session, hwnd, &monitor);
    } else if !want_snapping && session.snapping {
        leave_snapping(session, hwnd);
    }
    if !session.snapping {
        return None;
    }
    let mut monitor_changed = false;
    if monitor.handle != session.monitor {
        let old_monitor = session.monitor;
        session.monitor = monitor.handle;
        let (zones, sensitivity) = zones_for(&monitor);
        session.zones = zones;
        session.sensitivity = sensitivity;
        session.highlighted.clear();
        session.initial_highlight.clear();
        let (all, _, _, _) = flags(&session.settings);
        if !all {
            overlay::hide_for(old_monitor);
        }
        monitor_changed = true;
    }
    let current = zones::zone_at(
        &session.zones,
        cursor,
        session.sensitivity,
        session.algorithm,
    )
    .map(|id| vec![id])
    .unwrap_or_default();
    let select_many = window::ctrl_pressed() || session.middle;
    let highlight = if select_many {
        // 多选：首次命中记为起点，之后取起点与当前命中的包围区间内全部分区
        if session.initial_highlight.is_empty() {
            session.initial_highlight = current.clone();
        }
        if session.initial_highlight.is_empty() {
            current
        } else {
            zones::combined_zone_range(&session.zones, &session.initial_highlight, &current)
        }
    } else {
        session.initial_highlight.clear();
        current
    };
    if !(force || monitor_changed || highlight != session.highlighted) {
        return None;
    }
    session.highlighted = highlight;
    Some((
        monitor,
        session.zones.clone(),
        session.highlighted.clone(),
        session.settings.clone(),
    ))
}
