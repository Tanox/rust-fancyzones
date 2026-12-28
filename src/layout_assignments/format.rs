//! `macos-layouts.json` 的严格解析与序列化（全部条目合法才返回，避免静默丢绑定）。

use serde_json::{Map, Value};

use super::Assignment;
use crate::backend::ZoneRect;

const ARRAY_NAME: &str = "applied-layouts";

/// 严格解析：根节点/数组缺失或任一条目字段不全即返回 `None`。
pub fn parse_list(raw: &str) -> Option<Vec<Assignment>> {
    let root: Value = serde_json::from_str(raw).ok()?;
    let items = root.get(ARRAY_NAME)?.as_array()?;
    let mut list = Vec::with_capacity(items.len());
    for item in items {
        list.push(parse_entry(item)?);
    }
    Some(list)
}

fn parse_entry(node: &Value) -> Option<Assignment> {
    let display_id = node.get("display-id")?.as_str()?.to_string();
    let zones_node = node.get("zones")?.as_array()?;
    let mut zones = Vec::with_capacity(zones_node.len());
    for zone in zones_node {
        zones.push(parse_zone(zone)?);
    }
    Some(Assignment {
        display_id,
        display_name: node
            .get("display-name")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        layout_uuid: node
            .get("layout-uuid")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        layout_name: node
            .get("layout-name")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        zones,
    })
}

fn parse_zone(node: &Value) -> Option<ZoneRect> {
    let num = |key: &str| node.get(key).and_then(|v| v.as_f64()).map(|v| v as f32);
    Some(ZoneRect {
        left: num("left")?,
        top: num("top")?,
        right: num("right")?,
        bottom: num("bottom")?,
    })
}

pub fn serialize_list(list: &[Assignment]) -> String {
    let entries: Vec<Value> = list
        .iter()
        .map(|item| {
            let zones: Vec<Value> = item
                .zones
                .iter()
                .map(|zone| {
                    let mut obj = Map::new();
                    obj.insert("left".into(), Value::from(zone.left));
                    obj.insert("top".into(), Value::from(zone.top));
                    obj.insert("right".into(), Value::from(zone.right));
                    obj.insert("bottom".into(), Value::from(zone.bottom));
                    Value::Object(obj)
                })
                .collect();
            let mut obj = Map::new();
            obj.insert("display-id".into(), Value::String(item.display_id.clone()));
            obj.insert(
                "display-name".into(),
                Value::String(item.display_name.clone()),
            );
            obj.insert(
                "layout-uuid".into(),
                Value::String(item.layout_uuid.clone()),
            );
            obj.insert(
                "layout-name".into(),
                Value::String(item.layout_name.clone()),
            );
            obj.insert("zones".into(), Value::Array(zones));
            Value::Object(obj)
        })
        .collect();
    let mut root = Map::new();
    root.insert(ARRAY_NAME.into(), Value::Array(entries));
    serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_else(|_| "{}".to_string())
}
