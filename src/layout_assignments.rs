//! macOS 吸附后端的布局绑定存储：显示器 → 布局分区（`macos-layouts.json`）。
//! 与 Windows 本体无关，独立文件；同样采用 `.bak` 备份 + `.tmp` 临时文件 + `fs::copy` 覆盖，
//! 写后回读校验。全平台编译，非 macOS 目标暂无调用方（允许 dead_code）。

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;

use crate::backend::ZoneRect;
use crate::store;

const FILE_NAME: &str = "macos-layouts.json";
const ARRAY_NAME: &str = "applied-layouts";

/// 一条显示器布局绑定。
#[derive(Clone, Debug)]
pub struct Assignment {
    pub display_id: String,
    pub display_name: String,
    pub layout_uuid: String,
    pub layout_name: String,
    pub zones: Vec<ZoneRect>,
}

pub fn file() -> PathBuf {
    store::config_dir().join(FILE_NAME)
}

fn backup_file() -> PathBuf {
    store::config_dir().join(format!("{FILE_NAME}.bak"))
}

/// 读取全部绑定；文件缺失或损坏时返回空列表（损坏时尝试 `.bak`）。
pub fn load_all() -> Vec<Assignment> {
    let file = file();
    let Ok(raw) = fs::read_to_string(&file) else {
        return Vec::new();
    };
    if let Some(list) = parse_list(&raw) {
        return list;
    }
    let bak = backup_file();
    if let Ok(text) = fs::read_to_string(&bak) {
        if let Some(list) = parse_list(&text) {
            let _ = fs::copy(&bak, &file);
            return list;
        }
    }
    Vec::new()
}

/// 把绑定写入配置目录；同显示器已有条目则替换，其余保留。
pub fn assign(assignment: &Assignment) -> Result<(), String> {
    let dir = store::config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let file = file();
    let bak = backup_file();
    let mut list = load_all();
    upsert(&mut list, assignment.clone());
    let json = serialize_list(&list);
    if file.exists() {
        fs::copy(&file, &bak).map_err(|e| format!("备份 {FILE_NAME} 失败：{e}"))?;
    }
    let tmp = PathBuf::from(format!("{}.tmp", file.display()));
    fs::write(&tmp, &json).map_err(|e| format!("写入临时文件失败：{e}"))?;
    fs::copy(&tmp, &file).map_err(|e| format!("覆盖 {FILE_NAME} 失败：{e}"))?;
    let _ = fs::remove_file(&tmp);

    let verify = fs::read_to_string(&file)
        .ok()
        .and_then(|text| parse_list(&text))
        .map(|saved| {
            saved
                .iter()
                .any(|item| item.display_id == assignment.display_id)
        })
        .unwrap_or(false);
    if verify {
        Ok(())
    } else {
        if bak.exists() {
            let _ = fs::copy(&bak, &file);
        } else {
            let _ = fs::remove_file(&file);
        }
        Err("写入后校验失败，已从备份恢复".into())
    }
}

/// 查询某显示器当前绑定的布局。
pub fn find_for_display(display_id: &str) -> Option<Assignment> {
    load_all()
        .into_iter()
        .find(|item| item.display_id == display_id)
}

pub fn upsert(list: &mut Vec<Assignment>, assignment: Assignment) {
    match list
        .iter_mut()
        .find(|item| item.display_id == assignment.display_id)
    {
        Some(existing) => *existing = assignment,
        None => list.push(assignment),
    }
}

pub fn parse_list(raw: &str) -> Option<Vec<Assignment>> {
    let root: Value = serde_json::from_str(raw).ok()?;
    let items = root.get(ARRAY_NAME)?.as_array()?;
    Some(items.iter().filter_map(parse_entry).collect())
}

fn parse_entry(node: &Value) -> Option<Assignment> {
    let display_id = node.get("display-id")?.as_str()?.to_string();
    let zones = node
        .get("zones")?
        .as_array()?
        .iter()
        .filter_map(parse_zone)
        .collect();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(display_id: &str, name: &str) -> Assignment {
        Assignment {
            display_id: display_id.to_string(),
            display_name: "主显示器（1728×1117）".to_string(),
            layout_uuid: "{F248EE92-5B97-4275-8BF9-4EFFE5096A7D}".to_string(),
            layout_name: name.to_string(),
            zones: vec![
                ZoneRect {
                    left: 0.0,
                    top: 0.0,
                    right: 0.5,
                    bottom: 1.0,
                },
                ZoneRect {
                    left: 0.5,
                    top: 0.0,
                    right: 1.0,
                    bottom: 0.5,
                },
                ZoneRect {
                    left: 0.5,
                    top: 0.5,
                    right: 1.0,
                    bottom: 1.0,
                },
            ],
        }
    }

    #[test]
    fn roundtrip_serialize_parse() {
        let list = vec![sample("display-1", "主显示器（自定义）")];
        let json = serialize_list(&list);
        let parsed = parse_list(&json).expect("应能解析");
        assert_eq!(parsed.len(), 1);
        let entry = &parsed[0];
        assert_eq!(entry.display_id, "display-1");
        assert_eq!(entry.layout_uuid, "{F248EE92-5B97-4275-8BF9-4EFFE5096A7D}");
        assert_eq!(entry.zones.len(), 3);
        assert!((entry.zones[1].left - 0.5).abs() < 0.001);
        assert!((entry.zones[1].bottom - 0.5).abs() < 0.001);
    }

    #[test]
    fn upsert_replaces_same_display_and_keeps_others() {
        let mut list = vec![sample("display-1", "旧布局"), sample("display-2", "保留")];
        upsert(&mut list, sample("display-1", "新布局"));
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].layout_name, "新布局");
        assert_eq!(list[1].layout_name, "保留");

        upsert(&mut list, sample("display-3", "新增"));
        assert_eq!(list.len(), 3);
        assert_eq!(list[2].display_id, "display-3");
    }

    #[test]
    fn bad_input_is_rejected_gracefully() {
        assert!(parse_list("not json").is_none());
        assert!(parse_list("{}").is_none());
        assert!(parse_list("{\"applied-layouts\":\"x\"}").is_none());
        let parsed = parse_list("{\"applied-layouts\":[{\"zones\":[]}]}").unwrap();
        assert!(parsed.is_empty());
    }
}
