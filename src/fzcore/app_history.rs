//! 按应用持久化上次吸附分区（`app-zone-history.json`，字段对齐上游 `AppZoneHistory`）：
//! 以「进程完整路径 + `?AUMID`」为键，按工作区身份（显示器 + 虚拟桌面 + 布局 uuid）记录分区集合，
//! 供 `appLastZone_moveWindows` 在同类应用新窗口出现时回到上次分区。

use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};
use windows::Win32::Foundation::HWND;

use crate::ids::NULL_GUID;
use crate::json_util::{number, text};
use crate::store;

use super::app_id::process_path_with_aumid;
use super::applied::find_for_monitor;
use super::desktop;
use super::monitor::MonitorGeom;
use super::state;
use super::viewport;

fn history_file() -> PathBuf {
    store::config_dir().join("app-zone-history.json")
}

fn load_root() -> Value {
    fs::read_to_string(history_file())
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({ "app-zone-history": [] }))
}

/// 设备条目是否属于当前虚拟桌面（旧版本写入的空值 / `NULL_GUID` 视为任意桌面）。
fn desktop_matches(device: &Value, desktop: &str) -> bool {
    let stored = text(device.get("virtual-desktop"));
    stored.is_empty()
        || stored.eq_ignore_ascii_case(NULL_GUID)
        || stored.eq_ignore_ascii_case(desktop)
}

/// 设备条目是否匹配该显示器与虚拟桌面。
fn device_matches(device: &Value, monitor: &MonitorGeom, desktop: &str) -> bool {
    text(device.get("monitor")) == monitor.monitor.monitor
        && text(device.get("monitor-instance")) == monitor.monitor.instance
        && number(device.get("monitor-number"), 0) == monitor.monitor.number
        && desktop_matches(device, desktop)
}

/// 在历史根节点里查某应用在指定工作区与布局下的分区集合（空集合视为无记录）。
fn lookup_in(
    root: &Value,
    app_path: &str,
    monitor: &MonitorGeom,
    layout_uuid: &str,
    desktop: &str,
) -> Option<Vec<usize>> {
    let list = root.get("app-zone-history")?.as_array()?;
    let entry = list
        .iter()
        .find(|e| text(e.get("app-path")).eq_ignore_ascii_case(app_path))?;
    for item in entry.get("history")?.as_array()? {
        let device = item.get("device")?;
        let uuid_ok = text(item.get("zoneset-uuid")).eq_ignore_ascii_case(layout_uuid);
        if !device_matches(device, monitor, desktop) || !uuid_ok {
            continue;
        }
        let zones: Vec<usize> = item
            .get("zone-index-set")?
            .as_array()?
            .iter()
            .filter_map(|v| usize::try_from(number(Some(v), -1)).ok())
            .collect();
        if zones.is_empty() {
            return None;
        }
        return Some(zones);
    }
    None
}

/// 写入（或更新）一条应用分区历史，保留文件里其它应用与未知字段。
fn upsert_in(
    root: &mut Value,
    app_path: &str,
    monitor: &MonitorGeom,
    layout_uuid: &str,
    zones: &[usize],
    desktop: &str,
) {
    let device = json!({
        "monitor": monitor.monitor.monitor,
        "monitor-instance": monitor.monitor.instance,
        "serial-number": monitor.monitor.serial,
        "monitor-number": monitor.monitor.number,
        "virtual-desktop": desktop,
    });
    let indexes: Vec<Value> = zones.iter().map(|z| json!(*z as i64)).collect();
    let Some(obj) = root.as_object_mut() else {
        return;
    };
    let list = obj.entry("app-zone-history").or_insert_with(|| json!([]));
    let Some(list) = list.as_array_mut() else {
        return;
    };
    let pos = list
        .iter()
        .position(|e| text(e.get("app-path")).eq_ignore_ascii_case(app_path));
    let entry = match pos {
        Some(i) => &mut list[i],
        None => {
            list.push(json!({ "app-path": app_path, "history": [] }));
            let Some(last) = list.last_mut() else {
                return;
            };
            last
        }
    };
    let Some(history) = entry.get_mut("history").and_then(|h| h.as_array_mut()) else {
        return;
    };
    for item in history.iter_mut() {
        let matches = item
            .get("device")
            .map(|d| device_matches(d, monitor, desktop))
            .unwrap_or(false);
        if matches {
            item["zoneset-uuid"] = json!(layout_uuid);
            item["zone-index-set"] = Value::Array(indexes);
            // 旧条目为空值 / NULL_GUID 桌面时补记为当前桌面
            item["device"]["virtual-desktop"] = json!(desktop);
            return;
        }
    }
    history.push(json!({
        "zoneset-uuid": layout_uuid,
        "zone-index-set": indexes,
        "device": device,
    }));
}

/// 查询窗口所属应用在当前工作区与布局下的上次分区。
pub fn lookup(hwnd: HWND, monitor: &MonitorGeom, layout_uuid: &str) -> Option<Vec<usize>> {
    let app = process_path_with_aumid(hwnd);
    if app.is_empty() {
        return None;
    }
    lookup_in(
        &load_root(),
        &app,
        monitor,
        layout_uuid,
        &desktop::current(),
    )
}

/// 记录窗口吸附结果（拖拽或键盘吸附成功后调用）。
pub fn remember_for(hwnd: HWND, monitor_handle: isize, zones: &[usize]) {
    if zones.is_empty() {
        return;
    }
    let app = process_path_with_aumid(hwnd);
    if app.is_empty() {
        return;
    }
    let Some(monitor) = viewport::by_handle(monitor_handle) else {
        return;
    };
    let layout = state::with(|s| find_for_monitor(&s.applied, &monitor));
    let mut root = load_root();
    upsert_in(
        &mut root,
        &app,
        &monitor,
        &layout.uuid,
        zones,
        &desktop::current(),
    );
    if let Ok(json) = serde_json::to_string_pretty(&root) {
        let _ = store::write_verified(&history_file(), &json);
    }
}

#[path = "app_history_sync.rs"]
mod sync;
pub use sync::sync_virtual_desktops;

#[path = "app_history_remove.rs"]
mod remove;
pub use remove::remove_for;

#[cfg(test)]
#[path = "app_history_tests.rs"]
mod tests;
