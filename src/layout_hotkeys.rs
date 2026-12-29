//! `layout-hotkeys.json` 读写：自定义布局的快速切换数字键（0–9）。
//! 编辑器与 CLI 共用；写盘走 `store::write_verified`（备份 `.bak` + 回读校验），保留未知字段。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::json_util::{number, text};
use crate::store;

const FILE_NAME: &str = "layout-hotkeys.json";
const ROOT_KEY: &str = "layout-hotkeys";

pub fn file_in(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// 读取 uuid（小写）→ 数字键映射；文件缺失或内容异常时视为空。
pub fn map() -> HashMap<String, i32> {
    map_in(&store::config_dir())
}

pub fn map_in(dir: &Path) -> HashMap<String, i32> {
    load_in(dir)
        .into_iter()
        .map(|(key, uuid)| (uuid.to_ascii_lowercase(), key))
        .collect()
}

/// 读取全部有效条目（键 0–9），保持文件顺序。
pub fn load_in(dir: &Path) -> Vec<(i32, String)> {
    let Ok(raw) = fs::read_to_string(file_in(dir)) else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    let Some(items) = root.get(ROOT_KEY).and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|node| {
            let key = number(node.get("key"), -1);
            let uuid = text(node.get("layout-id"));
            ((0..=9).contains(&key) && !uuid.is_empty()).then_some((key, uuid))
        })
        .collect()
}

fn read_root(file: &Path) -> Result<Value, String> {
    let raw = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(serde_json::json!({ "layout-hotkeys": [] }));
        }
        Err(err) => return Err(format!("读取 {FILE_NAME} 失败：{err}")),
    };
    let root: Value =
        serde_json::from_str(&raw).map_err(|err| format!("解析 {FILE_NAME} 失败：{err}"))?;
    if !root.is_object() {
        return Err(format!("{FILE_NAME} 根节点不是对象"));
    }
    Ok(root)
}

fn write_root(file: &Path, root: &Value) -> Result<(), String> {
    let json = serde_json::to_string_pretty(root).map_err(|err| err.to_string())?;
    store::write_verified(file, &json).map_err(|err| format!("写入 {} 失败：{err}", file.display()))
}

/// 设置某布局的快速切换数字键；`None` 表示移除。同时移除同布局旧条目与占用该数字键的其它条目。
pub fn set(uuid: &str, key: Option<i32>) -> Result<(), String> {
    set_in(&store::config_dir(), uuid, key)
}

pub fn set_in(dir: &Path, uuid: &str, key: Option<i32>) -> Result<(), String> {
    let trimmed = uuid.trim();
    if trimmed.is_empty() {
        return Err("布局 uuid 不能为空".to_string());
    }
    if let Some(k) = key {
        if !(0..=9).contains(&k) {
            return Err("快速切换热键需为 0–9 或留空".to_string());
        }
    }
    let file = file_in(dir);
    let mut root = read_root(&file)?;
    let Some(obj) = root.as_object_mut() else {
        return Err(format!("{FILE_NAME} 根节点不是对象"));
    };
    let items = match obj.get_mut(ROOT_KEY) {
        Some(Value::Array(items)) => items,
        Some(_) => return Err(format!("{ROOT_KEY} 不是数组")),
        None => {
            obj.insert(ROOT_KEY.into(), Value::Array(Vec::new()));
            match obj.get_mut(ROOT_KEY).and_then(|v| v.as_array_mut()) {
                Some(items) => items,
                None => return Err(format!("{ROOT_KEY} 不是数组")),
            }
        }
    };
    let before = items.len();
    let mut found = false;
    items.retain_mut(|node| {
        let same_layout = text(node.get("layout-id")).eq_ignore_ascii_case(trimmed);
        if same_layout {
            let Some(k) = key else {
                return false;
            };
            // 同一布局改键：原地更新 key，保留条目里的未知字段
            if let Some(obj) = node.as_object_mut() {
                obj.insert("key".into(), Value::Number(k.into()));
            } else {
                *node = serde_json::json!({ "layout-id": trimmed, "key": k });
            }
            found = true;
            return true;
        }
        // 移除占用目标数字键的其它布局条目
        key != Some(number(node.get("key"), -1))
    });
    let removed = before - items.len();
    if let Some(k) = key {
        if !found {
            items.push(serde_json::json!({ "layout-id": trimmed, "key": k }));
        }
    } else if removed == 0 {
        return Ok(());
    }
    items.sort_by_key(|node| number(node.get("key"), 99));
    write_root(&file, &root)
}

/// 删除布局后清理其快速切换热键记录（文件或条目不存在时不写盘）。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn prune_in(dir: &Path, uuid: &str) -> Result<(), String> {
    let file = file_in(dir);
    if !file.exists() {
        return Ok(());
    }
    let mut root = read_root(&file)?;
    let Some(items) = root.get_mut(ROOT_KEY).and_then(|v| v.as_array_mut()) else {
        return Ok(());
    };
    let before = items.len();
    items.retain(|node| !text(node.get("layout-id")).eq_ignore_ascii_case(uuid.trim()));
    if items.len() == before {
        return Ok(());
    }
    write_root(&file, &root)
}

#[cfg(test)]
#[path = "layout_hotkeys_tests.rs"]
mod tests;
