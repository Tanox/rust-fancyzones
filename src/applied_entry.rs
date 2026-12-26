//! applied-layouts.json 条目的设备匹配与构造。

use serde_json::{Map, Value};

use crate::ids::NULL_GUID;
use crate::json_util::{number, text};
use crate::layouts::LayoutView;
use crate::monitors::Monitor;

/// 与本体 `FancyZonesDataTypes::operator==(DeviceId, DeviceId)` 一致：
/// monitor 必须相同；instance 不同时退回比较 monitor-number。
pub(super) fn device_matches(device: &Value, monitor: &Monitor) -> bool {
    let id = text(device.get("monitor"));
    if id != monitor.monitor {
        return false;
    }
    let instance = text(device.get("monitor-instance"));
    if instance != monitor.instance {
        number(device.get("monitor-number"), 0) == monitor.number
    } else {
        true
    }
}

pub(super) fn build_entry(
    existing: Option<&Value>,
    layout: &LayoutView,
    monitor: &Monitor,
) -> Value {
    let mut device = match existing {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    device.insert("monitor".into(), Value::String(monitor.monitor.clone()));
    device.insert(
        "monitor-instance".into(),
        Value::String(monitor.instance.clone()),
    );
    device.insert(
        "monitor-number".into(),
        Value::Number(monitor.number.into()),
    );
    let old_serial = existing
        .and_then(|d| d.get("serial-number"))
        .map(|v| text(Some(v)))
        .unwrap_or_default();
    let serial = if monitor.serial.is_empty() {
        old_serial
    } else {
        monitor.serial.clone()
    };
    device.insert("serial-number".into(), Value::String(serial));
    let vd = if monitor.virtual_desktop.is_empty() {
        NULL_GUID.to_string()
    } else {
        monitor.virtual_desktop.clone()
    };
    device.insert("virtual-desktop".into(), Value::String(vd));

    let mut applied = Map::new();
    applied.insert("uuid".into(), Value::String(layout.uuid.clone()));
    applied.insert("type".into(), Value::String(layout.apply_type.clone()));
    applied.insert("show-spacing".into(), Value::Bool(layout.show_spacing));
    applied.insert("spacing".into(), Value::Number(layout.spacing.into()));
    applied.insert("zone-count".into(), Value::Number(layout.zone_count.into()));
    applied.insert(
        "sensitivity-radius".into(),
        Value::Number(layout.sensitivity_radius.into()),
    );

    let mut entry = Map::new();
    entry.insert("device".into(), Value::Object(device));
    entry.insert("applied-layout".into(), Value::Object(applied));
    Value::Object(entry)
}
