//! 解除吸附时清理按应用分区历史（对齐上游 `AppZoneHistory::RemoveAppLastZone`）。

use serde_json::Value;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible};

use crate::fzcore::applied::find_for_monitor;
use crate::fzcore::desktop;
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::state;
use crate::fzcore::viewport;
use crate::json_util::text;
use crate::store;

use super::{device_matches, history_file, load_root, process_path_with_aumid};

/// 在历史根节点里移除该应用在当前显示器 / 虚拟桌面 / 布局下的条目，返回是否有改动。
pub(super) fn remove_in(
    root: &mut Value,
    app_path: &str,
    monitor: &MonitorGeom,
    layout_uuid: &str,
    desktop: &str,
) -> bool {
    let Some(list) = root
        .get_mut("app-zone-history")
        .and_then(Value::as_array_mut)
    else {
        return false;
    };
    let Some(pos) = list
        .iter()
        .position(|e| text(e.get("app-path")).eq_ignore_ascii_case(app_path))
    else {
        return false;
    };
    let Some(items) = list[pos].get_mut("history").and_then(Value::as_array_mut) else {
        return false;
    };
    let before = items.len();
    items.retain(|item| {
        let Some(device) = item.get("device") else {
            return true;
        };
        let same_layout = text(item.get("zoneset-uuid")).eq_ignore_ascii_case(layout_uuid);
        !(same_layout && device_matches(device, monitor, desktop))
    });
    let changed = items.len() != before;
    if items.is_empty() {
        list.remove(pos);
        return true;
    }
    changed
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
    let list = &mut *(data.0 as *mut Vec<HWND>);
    list.push(hwnd);
    BOOL(1)
}

/// 同应用其它可见窗口是否仍带着与本窗口相同的分区属性（对齐上游「同应用其它窗口仍占相同 zone 则不删历史」）。
fn another_window_has_zones(hwnd: HWND, app: &str, zones: &[usize]) -> bool {
    if zones.is_empty() {
        return false;
    }
    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize));
    }
    list.into_iter().any(|other| {
        other != hwnd
            && unsafe { IsWindowVisible(other).as_bool() }
            && crate::fzcore::window_props::retrieve_zones(other) == zones
            && process_path_with_aumid(other).eq_ignore_ascii_case(app)
    })
}

/// 窗口解除吸附后移除它所属应用在当前工作区、当前虚拟桌面下的历史记录。
pub fn remove_for(hwnd: HWND, monitor_handle: isize) {
    let app = process_path_with_aumid(hwnd);
    if app.is_empty() {
        return;
    }
    let Some(monitor) = viewport::by_handle(monitor_handle) else {
        return;
    };
    // 须在窗口属性被清除前调用（对齐上游 `WorkArea::Unsnap` 顺序）
    let zones = crate::fzcore::window_props::retrieve_zones(hwnd);
    if another_window_has_zones(hwnd, &app, &zones) {
        return;
    }
    let layout = state::with(|s| find_for_monitor(&s.applied, &monitor));
    let mut root = load_root();
    if !remove_in(&mut root, &app, &monitor, &layout.uuid, &desktop::current()) {
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(&root) {
        let _ = store::write_verified(&history_file(), &json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_zone_stamps_never_keep_history() {
        // 窗口没有分区属性（从未吸附）时不因其它窗口而保留历史
        assert!(!another_window_has_zones(HWND::default(), "C:\\a.exe", &[]));
    }
}
