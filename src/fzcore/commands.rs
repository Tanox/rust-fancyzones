//! 键盘吸附与窗口切换命令（键盘钩子回调里调用）。

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use crate::applied::apply_layout;
use crate::layouts::list_views;

use super::flash;
use super::layout_label;
use super::monitor::{self, MonitorGeom};
use super::new_window;
use super::state::{self, Assignment};
use super::viewport;
use super::window;
use super::window_corner;
use super::zones::{self, PixelZone};

#[path = "commands_cycle.rs"]
mod cycle;
#[path = "commands_rotate.rs"]
mod rotate;
pub use cycle::cycle_windows;
pub use rotate::rotate_windows_across_monitors;

fn zones_for(monitor: &MonitorGeom) -> (Vec<PixelZone>, i32) {
    let layout = state::with(|s| super::applied::find_for_monitor(&s.applied, monitor));
    let zones = zones::zones_for(monitor, &layout);
    (zones, layout.sensitivity_radius)
}

/// 当前窗口所在分区（按窗口中心命中，最小面积优先）。
fn current_zone(hwnd: HWND, zones: &[PixelZone], sensitivity: i32) -> Option<usize> {
    let rect = window::window_rect(hwnd);
    let center = POINT {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
    };
    zones::zone_at(zones, center, sensitivity, 0)
}

/// 判断 `Win+方向键` 是否应执行键盘吸附（无原型已完成拦截）。
pub fn snap_by_keyboard(vk: u32, across_monitors: bool) -> bool {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return false;
    }
    let settings = state::with(|s| s.settings.clone());
    if !window::is_processable(hwnd, &settings) {
        return false;
    }
    let Some(monitor) = viewport::for_window(hwnd) else {
        return false;
    };
    let (zones, sensitivity) = zones_for(&monitor);
    if zones.is_empty() {
        return false;
    }
    let rect = window::window_rect(hwnd);
    let current = current_zone(hwnd, &zones, sensitivity);
    if let Some(target) = zones::zone_in_direction(&zones, &rect, current, vk) {
        return snap_to(hwnd, &monitor, &zones, target);
    }
    if !across_monitors || viewport::enabled() {
        // 跨显示器分区时合成工作区已覆盖全部显示器，无需再拼其它显示器分区
        return false;
    }
    // 当前显示器该方向没有分区：在全部显示器分区里按方向找下一个
    let mut combined: Vec<PixelZone> = Vec::new();
    let mut owners: Vec<(MonitorGeom, usize)> = Vec::new();
    for m in monitor::all() {
        if m.handle == monitor.handle {
            continue;
        }
        let (mz, _) = zones_for(&m);
        for zone in mz {
            let id = combined.len();
            combined.push(PixelZone {
                id,
                rect: zone.rect,
            });
            owners.push((m.clone(), zone.id));
        }
    }
    let Some(pick) = zones::zone_in_direction(&combined, &rect, None, vk) else {
        return false;
    };
    let (target_monitor, zone_id) = &owners[pick];
    let (target_zones, _) = zones_for(target_monitor);
    snap_to(hwnd, target_monitor, &target_zones, *zone_id)
}

fn snap_to(hwnd: HWND, monitor: &MonitorGeom, zones: &[PixelZone], zone_id: usize) -> bool {
    window::save_window_size(hwnd);
    if window::snap_to_zones(hwnd, zones, &[zone_id]).is_none() {
        return false;
    }
    // 吸附后按设置取消窗口圆角
    let disable_corners = state::with(|s| s.settings.disable_round_corners);
    window_corner::apply(hwnd, disable_corners);
    state::with(|s| {
        s.snapped.insert(
            hwnd.0 as isize,
            Assignment {
                monitor: monitor.handle,
                zones: vec![zone_id],
            },
        );
    });
    // 记下最近吸附的分区，供「新窗口回到上次分区」使用
    let last = state::with(|s| s.snapped.get(&(hwnd.0 as isize)).cloned());
    if let Some(last) = last {
        new_window::remember_zone(last);
    }
    // 按应用记录上次吸附分区（app-zone-history.json）
    super::app_history::remember_for(hwnd, monitor.handle, &[zone_id]);
    true
}

/// 快速布局切换（`Win+Ctrl+Alt+数字`）：把指定自定义布局套用到光标所在显示器。
pub fn apply_layout_hotkey(uuid: &str) -> bool {
    let cursor = window::cursor_pos();
    let Some(monitor) = viewport::for_point(cursor) else {
        return false;
    };
    let Some(view) = list_views()
        .into_iter()
        .find(|v| v.uuid.eq_ignore_ascii_case(uuid))
    else {
        return false;
    };
    if apply_layout(&view, &monitor.monitor).is_err() {
        return false;
    }
    state::reload_applied();
    // 布局切换后按设置显示布局名标签
    let settings = state::with(|s| s.settings.clone());
    layout_label::show(&view.name, &monitor, &settings);
    // 快速切换布局时闪现新分区（拖拽中不闪现，对齐上游 FlashZones 的 !dragging 判断）
    if !super::drag::is_active()
        && flash::should_flash(
            settings.quick_layout_switch,
            settings.flash_zones_on_quick_switch,
        )
    {
        flash::show_zones(&settings);
    }
    true
}
