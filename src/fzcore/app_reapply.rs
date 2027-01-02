//! 配置变化后按设置重新摆放已吸附窗口。

use std::ffi::c_void;

use windows::Win32::Foundation::HWND as H;
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, IsWindowVisible};

use crate::fzcore::settings::Settings;
use crate::fzcore::state;
use crate::fzcore::window;

/// 重排触发原因：两类原因对应两个不同的设置开关（对齐 PowerToys 原版语义）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReapplyReason {
    /// 分区集/配置变化（设置与布局热加载）→ `fancyzones_zoneSetChange_moveWindows`
    ZoneSetChanged,
    /// 显示或工作区变化（换分辨率/拔插显示器）→ `fancyzones_displayOrWorkAreaChange_moveWindows`
    DisplayChanged,
}

/// 该原因下是否应移动已吸附窗口。
pub fn allows_move(reason: ReapplyReason, settings: &Settings) -> bool {
    match reason {
        ReapplyReason::ZoneSetChanged => settings.zone_set_change_move_windows,
        ReapplyReason::DisplayChanged => settings.display_or_work_area_change_move_windows,
    }
}

/// 按设置重新摆放已吸附窗口、清理已销毁窗口的记录。
pub fn reapply_snapped(reason: ReapplyReason) {
    let settings = state::with(|s| s.settings.clone());
    let allowed = allows_move(reason, &settings);
    let list: Vec<isize> = state::with(|s| s.snapped.keys().copied().collect());
    for raw in list {
        let hwnd = H(raw as *mut c_void);
        // SAFETY: `hwnd` 可能已被销毁，`IsWindow` / `IsWindowVisible` 对任意句柄都只读返回
        // 布尔，不接管所有权、不解引用窗口内部结构。
        let alive = unsafe { IsWindow(Some(hwnd)).as_bool() && IsWindowVisible(hwnd).as_bool() };
        if !alive {
            state::with(|s| s.snapped.remove(&raw));
            continue;
        }
        if !allowed {
            continue;
        }
        let assignment = state::with(|s| s.snapped.get(&raw).cloned());
        let Some(assignment) = assignment else {
            continue;
        };
        let Some(monitor) = crate::fzcore::viewport::by_handle(assignment.monitor) else {
            continue;
        };
        let layout =
            state::with(|s| crate::fzcore::applied::find_for_monitor(&s.applied, &monitor));
        let zones = crate::fzcore::zones::zones_for(&monitor, &layout);
        window::snap_to_zones(hwnd, &zones, &assignment.zones);
        // 重新套用布局后同样按设置取消圆角
        crate::fzcore::window_corner::apply(hwnd, settings.disable_round_corners);
    }
}

#[cfg(test)]
#[path = "app_reapply_tests.rs"]
mod tests;
