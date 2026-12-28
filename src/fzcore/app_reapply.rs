//! 配置变化后按设置重新摆放已吸附窗口。

use std::ffi::c_void;

use windows::Win32::Foundation::HWND as H;
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, IsWindowVisible};

use crate::fzcore::state;
use crate::fzcore::window;

/// 配置变化后按设置重新摆放已吸附窗口、清理已销毁窗口的记录。
pub fn reapply_snapped() {
    let settings = state::with(|s| s.settings.clone());
    let list: Vec<isize> = state::with(|s| s.snapped.keys().copied().collect());
    for raw in list {
        let hwnd = H(raw as *mut c_void);
        let alive = unsafe { IsWindow(Some(hwnd)).as_bool() && IsWindowVisible(hwnd).as_bool() };
        if !alive {
            state::with(|s| s.snapped.remove(&raw));
            continue;
        }
        if !settings.zone_set_change_move_windows {
            continue;
        }
        let assignment = state::with(|s| s.snapped.get(&raw).cloned());
        let Some(assignment) = assignment else {
            continue;
        };
        let Some(monitor) = crate::fzcore::monitor::by_handle(assignment.monitor) else {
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
