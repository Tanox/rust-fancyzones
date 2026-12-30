//! 键盘吸附与窗口切换命令（键盘钩子回调里调用）。

use windows::Win32::Foundation::HWND;

use crate::applied::apply_layout;
use crate::layouts::list_views;

use super::flash;
use super::layout_label;
use super::monitor::MonitorGeom;
use super::new_window;
use super::state::{self, Assignment};
use super::viewport;
use super::window;
use super::window_corner;
use super::zones::{self, PixelZone};

#[path = "commands_cycle.rs"]
mod cycle;
#[path = "commands_extend.rs"]
mod extend;
#[path = "commands_geom.rs"]
mod geom;
#[path = "commands_keyboard.rs"]
mod keyboard;
#[path = "commands_rotate.rs"]
mod rotate;
pub use cycle::cycle_windows;
pub use keyboard::snap_by_keyboard;
pub use rotate::rotate_windows_across_monitors;

fn zones_for(monitor: &MonitorGeom) -> (Vec<PixelZone>, i32) {
    let layout = state::with(|s| super::applied::find_for_monitor(&s.applied, monitor));
    let zones = zones::zones_for(monitor, &layout);
    (zones, layout.sensitivity_radius)
}

/// 把窗口吸附到若干分区（合并矩形），同步吸附记录、最近分区、应用历史与圆角样式。
pub(super) fn snap_to_zones(
    hwnd: HWND,
    monitor: &MonitorGeom,
    zones: &[PixelZone],
    ids: &[usize],
) -> bool {
    window::save_window_size(hwnd);
    if window::snap_to_zones(hwnd, zones, ids).is_none() {
        return false;
    }
    // 吸附后按设置取消窗口圆角
    let disable_corners = state::with(|s| s.settings.disable_round_corners);
    window_corner::apply(hwnd, disable_corners);
    // 分区集合写入窗口自身属性，重启或状态丢失后仍可读回
    super::window_props::stamp_zones(hwnd, ids);
    let raw = hwnd.0 as isize;
    state::with(|s| {
        s.snapped.insert(
            raw,
            Assignment {
                monitor: monitor.handle,
                zones: ids.to_vec(),
            },
        );
    });
    // 记下最近吸附的分区，供「新窗口回到上次分区」使用
    let last = state::with(|s| s.snapped.get(&raw).cloned());
    if let Some(last) = last {
        new_window::remember_zone(last);
    }
    // 按应用记录上次吸附分区（app-zone-history.json）
    super::app_history::remember_for(hwnd, monitor.handle, ids);
    true
}

fn snap_to(hwnd: HWND, monitor: &MonitorGeom, zones: &[PixelZone], zone_id: usize) -> bool {
    snap_to_zones(hwnd, monitor, zones, &[zone_id])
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
