//! 布局编辑数据层的写操作：保存名称/间距、新增默认布局、删除布局；
//! 写盘走 `store::write_verified`（备份 `.bak` + 回读校验）并保留未知字段。

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::json_util::text;
use crate::store;

use super::applied::{prune_applied, sync_applied_spacing};
use super::new::layout_from_template;
use super::{layouts_file_in, EditorLayout, MAX_SPACING, MIN_SPACING};

/// 保存名称与间距：先写 `custom-layouts.json`（备份 + 回读校验覆盖），
/// 再同步 `applied-layouts.json` 中引用该布局的条目（网格布局才写间距）。
pub(crate) fn save_edit(uuid: &str, name: &str, spacing: i32) -> Result<(), String> {
    save_edit_in(&store::config_dir(), uuid, name, spacing)
}

pub(crate) fn save_edit_in(dir: &Path, uuid: &str, name: &str, spacing: i32) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("布局名称不能为空".to_string());
    }
    if !(MIN_SPACING..=MAX_SPACING).contains(&spacing) {
        return Err(format!(
            "间距超出范围（{MIN_SPACING}–{MAX_SPACING}）：{spacing}"
        ));
    }
    let file = layouts_file_in(dir);
    let mut root = read_root(&file, false)?;
    let kind = {
        let node = find_layout(&mut root, uuid).ok_or_else(|| format!("找不到布局：{uuid}"))?;
        if let Some(obj) = node.as_object_mut() {
            obj.insert("name".into(), Value::String(trimmed.to_string()));
        }
        let kind = text(node.get("type")).to_ascii_lowercase();
        if kind == "grid" {
            let info = node
                .get_mut("info")
                .and_then(|i| i.as_object_mut())
                .ok_or_else(|| "布局缺少 info 对象，无法写入间距".to_string())?;
            info.insert("spacing".into(), Value::Number(spacing.into()));
        }
        kind
    };
    write_json(&file, &root)?;
    if kind == "grid" {
        sync_applied_spacing(dir, uuid, spacing)?;
    }
    Ok(())
}

/// 按模板下标新建网格布局（0 为默认 2×2）。
pub(crate) fn add_layout_from(template: usize, name: &str) -> Result<EditorLayout, String> {
    add_layout_from_in(&store::config_dir(), template, name)
}

pub(crate) fn add_layout_in(dir: &Path, name: &str) -> Result<EditorLayout, String> {
    add_layout_from_in(dir, 0, name)
}

pub(crate) fn add_layout_from_in(
    dir: &Path,
    template: usize,
    name: &str,
) -> Result<EditorLayout, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("布局名称不能为空".to_string());
    }
    let file = layouts_file_in(dir);
    let mut root = read_root(&file, true)?;
    let existing: Vec<String> = match root.get("custom-layouts") {
        Some(Value::Array(items)) => items.iter().map(|n| text(n.get("uuid"))).collect(),
        Some(_) => return Err("custom-layouts 不是数组".to_string()),
        None => Vec::new(),
    };
    let (layout, node) = layout_from_template(template, trimmed, &existing);
    let Some(obj) = root.as_object_mut() else {
        return Err("custom-layouts.json 根节点不是对象".to_string());
    };
    match obj.get_mut("custom-layouts") {
        Some(Value::Array(items)) => items.push(node),
        _ => {
            obj.insert("custom-layouts".into(), Value::Array(vec![node]));
        }
    }
    write_json(&file, &root)?;
    Ok(layout)
}

/// 删除指定布局（保留其它条目的未知字段），并清理引用它的已套用条目。
pub(crate) fn delete_layout(uuid: &str) -> Result<(), String> {
    delete_layout_in(&store::config_dir(), uuid)
}

pub(crate) fn delete_layout_in(dir: &Path, uuid: &str) -> Result<(), String> {
    let trimmed = uuid.trim();
    if trimmed.is_empty() {
        return Err("布局 uuid 不能为空".to_string());
    }
    let file = layouts_file_in(dir);
    let mut root = read_root(&file, false)?;
    let items = root
        .get_mut("custom-layouts")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| "缺少 custom-layouts 数组".to_string())?;
    let before = items.len();
    items.retain(|node| !text(node.get("uuid")).eq_ignore_ascii_case(trimmed));
    if items.len() == before {
        return Err(format!("找不到布局：{uuid}"));
    }
    write_json(&file, &root)?;
    prune_applied(dir, trimmed)?;
    super::defaults_io::clear_referencing(dir, trimmed)?;
    crate::layout_hotkeys::prune_in(dir, trimmed)
}

/// 读取 `custom-layouts.json` 根节点；`init_missing=true` 时缺失新建 `{"custom-layouts": []}`。
pub(super) fn read_root(file: &Path, init_missing: bool) -> Result<Value, String> {
    let raw = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(err) if init_missing && err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(serde_json::json!({ "custom-layouts": [] }));
        }
        Err(err) => return Err(format!("读取 custom-layouts.json 失败：{err}")),
    };
    let mut root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 custom-layouts.json 失败：{err}"))?;
    if init_missing && !root.is_object() {
        root = serde_json::json!({ "custom-layouts": [] });
    }
    Ok(root)
}

pub(super) fn find_layout<'a>(root: &'a mut Value, uuid: &str) -> Option<&'a mut Value> {
    root.get_mut("custom-layouts")?
        .as_array_mut()?
        .iter_mut()
        .find(|node| text(node.get("uuid")).eq_ignore_ascii_case(uuid))
}

pub(super) fn write_json(file: &Path, root: &Value) -> Result<(), String> {
    let json = serde_json::to_string_pretty(root).map_err(|err| err.to_string())?;
    store::write_verified(file, &json).map_err(|err| format!("写入 {} 失败：{err}", file.display()))
}
