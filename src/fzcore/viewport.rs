//! 跨显示器分区（`spanZonesAcrossMonitors`）：把所有显示器的工作区并成一个虚拟工作区，
//! 对齐上游 `FancyZones::UpdateWorkAreas` 中 monitor 为空的单一 WorkArea
//! （设备标识 `FancyZones` / `MultiMonitorDevice`，布局条目按该身份读写）。

use windows::Win32::Foundation::{HWND, POINT, RECT};

use crate::ids::NULL_GUID;
use crate::monitors::Monitor;

use super::monitor::{self, MonitorGeom};
use super::rect::RectExt;
use super::state;

/// 上游 `ZonedWindowProperties::MultiMonitorName` / `MultiMonitorInstance`。
pub const SPAN_MONITOR_NAME: &str = "FancyZones";
pub const SPAN_MONITOR_INSTANCE: &str = "MultiMonitorDevice";
/// 合成工作区使用的虚拟句柄（真实 HMONITOR 不会为 -1）。
pub const SPAN_HANDLE: isize = -1;

/// 当前设置是否开启跨显示器分区。
pub fn enabled() -> bool {
    state::with(|s| s.settings.span_zones_across_monitors)
}

/// 多个矩形的最小包围矩形（全部显示器工作区的合并结果）。
pub(crate) fn union_rects(rects: &[RECT]) -> Option<RECT> {
    let first = rects.first()?;
    Some(rects.iter().skip(1).fold(*first, |acc, r| RECT {
        left: acc.left.min(r.left),
        top: acc.top.min(r.top),
        right: acc.right.max(r.right),
        bottom: acc.bottom.max(r.bottom),
    }))
}

/// 把全部显示器的工作区并成一个虚拟显示器（无显示器时为 `None`）。
pub fn combined() -> Option<MonitorGeom> {
    let all = monitor::all();
    let first = all.first()?;
    let work = union_rects(&all.iter().map(|m| m.work).collect::<Vec<_>>())?;
    let primary = all.iter().find(|m| m.monitor.primary).unwrap_or(first);
    Some(MonitorGeom {
        handle: SPAN_HANDLE,
        monitor: Monitor {
            monitor: SPAN_MONITOR_NAME.into(),
            instance: SPAN_MONITOR_INSTANCE.into(),
            number: 0,
            serial: String::new(),
            virtual_desktop: NULL_GUID.to_string(),
            device_name: String::new(),
            width: work.width(),
            height: work.height(),
            primary: true,
        },
        work,
        dpi: primary.dpi,
    })
}

/// 按句柄取显示器：跨屏虚拟句柄返回合成工作区。
pub fn by_handle(raw: isize) -> Option<MonitorGeom> {
    if raw == SPAN_HANDLE {
        combined()
    } else {
        monitor::by_handle(raw)
    }
}

/// 屏幕点所在的生效视口（跨屏开启时为合成工作区）。
pub fn for_point(pt: POINT) -> Option<MonitorGeom> {
    if enabled() {
        combined().or_else(|| monitor::of_point(pt))
    } else {
        monitor::of_point(pt)
    }
}

/// 窗口所在的生效视口（跨屏开启时为合成工作区）。
pub fn for_window(hwnd: HWND) -> Option<MonitorGeom> {
    if enabled() {
        combined().or_else(|| monitor::of_window(hwnd))
    } else {
        monitor::of_window(hwnd)
    }
}

/// 当前参与分区渲染与吸附的视口集合：跨屏开启时只有合成工作区一个。
pub fn all() -> Vec<MonitorGeom> {
    if enabled() {
        combined().into_iter().collect()
    } else {
        monitor::all()
    }
}

#[cfg(test)]
#[path = "viewport_tests.rs"]
mod tests;
