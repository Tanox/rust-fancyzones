//! 读取 `applied-layouts.json` 并按显示器身份匹配生效的布局。
//! 匹配规则对齐本体 `FancyZonesDataTypes::operator==(DeviceId, DeviceId)`：
//! `monitor` 必须相同；`monitor-instance` 相同直接命中，不同则退回比较 `monitor-number`。

use serde_json::Value;

use crate::json_util::{flag, number, read_array_checked, text};

use super::monitor::MonitorGeom;

#[derive(Clone, Debug, PartialEq)]
pub struct AppliedLayout {
    pub uuid: String,
    pub layout_type: String,
    pub show_spacing: bool,
    pub spacing: i32,
    pub zone_count: i32,
    pub sensitivity_radius: i32,
}

impl Default for AppliedLayout {
    /// 未匹配任何条目时本体的默认布局：`priority-grid` 3 区。
    fn default() -> Self {
        Self {
            uuid: "{00000000-0000-0000-0000-000000000000}".into(),
            layout_type: "priority-grid".into(),
            show_spacing: true,
            spacing: 16,
            zone_count: 3,
            sensitivity_radius: 20,
        }
    }
}

#[derive(Clone, Debug)]
pub struct AppliedEntry {
    pub monitor: String,
    pub instance: String,
    pub number: i32,
    pub serial: String,
    pub layout: AppliedLayout,
}

pub fn load_entries() -> Vec<AppliedEntry> {
    try_load_entries().unwrap_or_default()
}

/// 严格版本：解析失败返回 `None`（供热加载跳过半截文件）。
pub fn try_load_entries() -> Option<Vec<AppliedEntry>> {
    Some(
        read_array_checked("applied-layouts.json", "applied-layouts")?
            .iter()
            .filter_map(parse_entry)
            .collect(),
    )
}

fn parse_entry(node: &Value) -> Option<AppliedEntry> {
    let device = node.get("device")?;
    let applied = node.get("applied-layout")?;
    let monitor = text(device.get("monitor"));
    if monitor.is_empty() {
        return None;
    }
    let uuid = text(applied.get("uuid"));
    let layout_type = match text(applied.get("type")) {
        t if t.is_empty() => "priority-grid".to_string(),
        t => t,
    };
    Some(AppliedEntry {
        monitor,
        instance: text(device.get("monitor-instance")),
        number: number(device.get("monitor-number"), 0),
        serial: text(device.get("serial-number")),
        layout: AppliedLayout {
            uuid,
            layout_type,
            show_spacing: flag(applied.get("show-spacing"), true),
            spacing: number(applied.get("spacing"), 16),
            zone_count: number(applied.get("zone-count"), 3).max(1),
            sensitivity_radius: number(applied.get("sensitivity-radius"), 20).max(0),
        },
    })
}

/// 设备身份匹配（与 `src\applied.rs` 的 `device_matches` 及本体 `DeviceId` 规则一致）。
pub fn entry_matches(entry: &AppliedEntry, monitor: &MonitorGeom) -> bool {
    if entry.monitor != monitor.monitor.monitor {
        return false;
    }
    if entry.instance == monitor.monitor.instance {
        return true;
    }
    entry.number == monitor.monitor.number
}

pub fn find_for_monitor(entries: &[AppliedEntry], monitor: &MonitorGeom) -> AppliedLayout {
    entries
        .iter()
        .find(|entry| entry_matches(entry, monitor))
        .map(|entry| entry.layout.clone())
        .unwrap_or_else(|| super::default_layouts::for_monitor(monitor))
}

/// 从 `applied-layouts.json` 的设备记录取序列号（编辑器参数用；无记录时为空串）。
pub fn serial_for(entries: &[AppliedEntry], monitor: &MonitorGeom) -> String {
    entries
        .iter()
        .find(|entry| entry_matches(entry, monitor))
        .map(|entry| entry.serial.clone())
        .unwrap_or_default()
}
