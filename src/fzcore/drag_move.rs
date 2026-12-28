//! 拖拽过程的覆盖层高亮更新（`EVENT_OBJECT_LOCATIONCHANGE`）。

use super::drag_snap::{
    enter_snapping, flags, hwnd_of, leave_snapping, show_overlays_data, zones_for,
};
use super::{monitor, overlay, window};

/// `EVENT_OBJECT_LOCATIONCHANGE`：拖拽过程，更新高亮分区。
pub fn on_location_change(hwnd_raw: isize) {
    let mut guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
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
    let highlight = crate::fzcore::zones::zone_at(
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
