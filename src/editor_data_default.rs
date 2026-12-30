//! 默认布局（`default-layouts.json`）写操作：把选中的自定义布局设为水平/垂直默认
//! （对齐上游 `FancyZonesEditorIO::SerializeDefaultLayouts`：模板 `uuid` 为空、自定义布局
//! `type` 为 `custom`，网格附带 `show-spacing` / `spacing`），支持恢复内置默认（移除该方向条目）
//! 与删除布局时清理引用；写盘走 `store::write_verified` 并保留其它条目与未知字段。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::json_util::{flag, number, text};
use crate::store;

use super::layouts_file_in;
use super::ops::{find_layout, read_root, write_json};

const HORIZONTAL: &str = "horizontal";
const VERTICAL: &str = "vertical";
const ARRAY: &str = "default-layouts";

pub(crate) fn defaults_file_in(dir: &Path) -> PathBuf {
    dir.join("default-layouts.json")
}

fn orientation(vertical: bool) -> &'static str {
    if vertical {
        VERTICAL
    } else {
        HORIZONTAL
    }
}

fn read_defaults(file: &Path) -> Result<Option<Value>, String> {
    let raw = match fs::read_to_string(file) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("读取 default-layouts.json 失败：{err}")),
    };
    let root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 default-layouts.json 失败：{err}"))?;
    Ok(Some(root))
}

/// 从 `custom-layouts.json` 构造自定义布局的默认条目（网格附带间距字段，画布只有 uuid/type）。
fn custom_entry(custom_root: &mut Value, uuid: &str) -> Result<Value, String> {
    let node =
        find_layout(custom_root, uuid).ok_or_else(|| format!("找不到布局：{uuid}"))?;
    let kind = text(node.get("type")).to_ascii_lowercase();
    let info = node.get("info");
    let pick = |key: &str| info.and_then(|i| i.get(key)).cloned();
    let spacing = pick("spacing");
    let show_spacing = pick("show-spacing");
    let mut layout = json!({ "uuid": uuid, "type": "custom" });
    if kind == "grid" {
        if let Some(obj) = layout.as_object_mut() {
            let show = flag(show_spacing.as_ref(), true);
            let spacing = number(spacing.as_ref(), 16);
            obj.insert("show-spacing".into(), json!(show));
            obj.insert("spacing".into(), json!(spacing));
        }
    }
    Ok(layout)
}

/// 把自定义布局设为某方向的默认布局；写入 `monitor-configuration-type` 条目，保留其它条目与未知字段。
pub(crate) fn set_default(uuid: &str, vertical: bool) -> Result<(), String> {
    set_default_in(&store::config_dir(), uuid, vertical)
}

pub(crate) fn set_default_in(dir: &Path, uuid: &str, vertical: bool) -> Result<(), String> {
    let trimmed = uuid.trim();
    if trimmed.is_empty() {
        return Err("布局 uuid 不能为空".to_string());
    }
    let layouts = layouts_file_in(dir);
    let mut custom_root = read_root(&layouts, false)?;
    let layout = custom_entry(&mut custom_root, trimmed)?;
    let file = defaults_file_in(dir);
    let mut root = read_defaults(&file)?.unwrap_or_else(|| json!({ ARRAY: [] }));
    let Some(obj) = root.as_object_mut() else {
        return Err("default-layouts.json 根节点不是对象".to_string());
    };
    let items = match obj.get_mut(ARRAY) {
        Some(Value::Array(items)) => items,
        Some(_) => return Err("default-layouts 不是数组".to_string()),
        None => {
            obj.insert(ARRAY.into(), Value::Array(Vec::new()));
            obj.get_mut(ARRAY)
                .and_then(|v| v.as_array_mut())
                .ok_or_else(|| "default-layouts 不是数组".to_string())?
        }
    };
    let orient = orientation(vertical);
    items.retain(|node| text(node.get("monitor-configuration-type")) != orient);
    items.push(json!({ "monitor-configuration-type": orient, "layout": layout }));
    write_json(&file, &root)
}

/// 恢复某方向的内置默认（移除该方向条目，本体回退 `priority-grid` / `rows`）。
pub(crate) fn reset_default(vertical: bool) -> Result<(), String> {
    reset_default_in(&store::config_dir(), vertical)
}

pub(crate) fn reset_default_in(dir: &Path, vertical: bool) -> Result<(), String> {
    let file = defaults_file_in(dir);
    let Some(mut root) = read_defaults(&file)? else {
        return Ok(());
    };
    let Some(items) = root.get_mut(ARRAY).and_then(|v| v.as_array_mut()) else {
        return Ok(());
    };
    let orient = orientation(vertical);
    let before = items.len();
    items.retain(|node| text(node.get("monitor-configuration-type")) != orient);
    if items.len() != before {
        write_json(&file, &root)?;
    }
    Ok(())
}

/// 删除布局后移除引用该布局的默认条目（该方向回退内置默认，对应上游 `DefaultLayoutsModel::Reset(uuid)`）。
pub(super) fn clear_referencing(dir: &Path, uuid: &str) -> Result<(), String> {
    let file = defaults_file_in(dir);
    let Some(mut root) = read_defaults(&file)? else {
        return Ok(());
    };
    let Some(items) = root.get_mut(ARRAY).and_then(|v| v.as_array_mut()) else {
        return Ok(());
    };
    let before = items.len();
    items.retain(|node| {
        let entry = text(node.get("layout").and_then(|l| l.get("uuid")));
        !entry.eq_ignore_ascii_case(uuid)
    });
    if items.len() != before {
        write_json(&file, &root)?;
    }
    Ok(())
}

/// 当前已设为默认的自定义布局 uuid（水平、垂直）；内置默认（`uuid` 为空）与其它类型不算。
pub(crate) fn default_uuids() -> (Option<String>, Option<String>) {
    default_uuids_in(&store::config_dir())
}

pub(crate) fn default_uuids_in(dir: &Path) -> (Option<String>, Option<String>) {
    let Ok(Some(root)) = read_defaults(&defaults_file_in(dir)) else {
        return (None, None);
    };
    let Some(items) = root.get(ARRAY).and_then(|v| v.as_array()) else {
        return (None, None);
    };
    let (mut horizontal, mut vertical) = (None, None);
    for node in items {
        let Some(layout) = node.get("layout") else {
            continue;
        };
        if !text(layout.get("type")).eq_ignore_ascii_case("custom") {
            continue;
        }
        let uuid = text(layout.get("uuid"));
        if uuid.is_empty() {
            continue;
        }
        match text(node.get("monitor-configuration-type")).as_str() {
            HORIZONTAL => horizontal = Some(uuid),
            VERTICAL => vertical = Some(uuid),
            _ => {}
        }
    }
    (horizontal, vertical)
}
