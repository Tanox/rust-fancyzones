//! 恢复期 settings.json 合并与键级差异明细。

// 恢复 UI 仅 Windows 消费；非 Windows 下本模块只被单元测试引用。
#![cfg_attr(not(windows), allow(dead_code))]

use serde_json::{Map, Value};

use crate::backup_format;
use crate::store;

/// 合并 settings.json：`properties` 键级合并且保留当前未知键，其它根字段以备份为准。
pub(super) fn merge_settings(current: &Value, incoming: &Value) -> Value {
    let mut out = if current.is_object() {
        current.clone()
    } else {
        Value::Object(Map::new())
    };
    let Some(obj) = out.as_object_mut() else {
        return out;
    };
    let cur_props = obj
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let inc_props = incoming
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    obj.insert(
        "properties".into(),
        Value::Object(store::merge_properties(&cur_props, &inc_props)),
    );
    if let Some(inc) = incoming.as_object() {
        for (key, value) in inc {
            if key != "properties" {
                obj.insert(key.clone(), value.clone());
            }
        }
    }
    out
}

/// settings.json 的键级差异明细（根字段与 `properties` 键名，最多列 6 项）。
pub(super) fn settings_diff_detail(current: &Value, merged: &Value) -> String {
    let mut keys: Vec<String> = Vec::new();
    collect_diff_keys(current.as_object(), merged.as_object(), &mut keys);
    collect_diff_keys(
        current.get("properties").and_then(Value::as_object),
        merged.get("properties").and_then(Value::as_object),
        &mut keys,
    );
    if keys.len() > 6 {
        keys.truncate(6);
        keys.push("…".into());
    }
    keys.join(", ")
}

fn collect_diff_keys(
    cur: Option<&Map<String, Value>>,
    new: Option<&Map<String, Value>>,
    keys: &mut Vec<String>,
) {
    if let (Some(cur), Some(new)) = (cur, new) {
        for key in new.keys().chain(cur.keys()) {
            if key != "properties" && cur.get(key) != new.get(key) && !keys.contains(key) {
                keys.push(key.clone());
            }
        }
    }
}

pub(super) fn same_json(a: &str, b: &str) -> bool {
    match (
        backup_format::canonical_json(a),
        backup_format::canonical_json(b),
    ) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}
