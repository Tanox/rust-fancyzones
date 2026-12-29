//! 布局编辑器的数据层：读写 `custom-layouts.json` 的名称与间距（保留未知字段），
//! 并把网格间距同步到 `applied-layouts.json` 中引用该布局的已套用条目，使本体热加载后立即生效。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::json_util::{flag, number, text};
use crate::store;

/// 间距允许范围（配置里存在负值历史数据，保留下限以兼容）。
pub(crate) const MIN_SPACING: i32 = -100;
pub(crate) const MAX_SPACING: i32 = 400;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EditorLayout {
    pub(crate) uuid: String,
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) spacing: i32,
    pub(crate) show_spacing: bool,
    pub(crate) sensitivity_radius: i32,
}

pub(crate) fn layouts_file_in(dir: &Path) -> PathBuf {
    dir.join("custom-layouts.json")
}

pub(crate) fn load_layouts() -> Result<Vec<EditorLayout>, String> {
    load_layouts_in(&store::config_dir())
}

/// 读取目录下的全部自定义布局；文件缺失视为空列表，解析失败返回原因。
pub(crate) fn load_layouts_in(dir: &Path) -> Result<Vec<EditorLayout>, String> {
    let path = layouts_file_in(dir);
    let raw = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("读取 custom-layouts.json 失败：{err}")),
    };
    let root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 custom-layouts.json 失败：{err}"))?;
    let items = root
        .get("custom-layouts")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(items
        .iter()
        .filter(|v| !v.is_null())
        .map(parse_layout)
        .collect())
}

fn parse_layout(node: &Value) -> EditorLayout {
    let info = node.get("info");
    let pick = |key: &str| info.and_then(|i| i.get(key));
    EditorLayout {
        uuid: text(node.get("uuid")),
        name: text(node.get("name")),
        kind: text(node.get("type")).to_ascii_lowercase(),
        spacing: number(pick("spacing"), 16),
        show_spacing: flag(pick("show-spacing"), true),
        sensitivity_radius: number(pick("sensitivity-radius"), 20),
    }
}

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
    let raw =
        fs::read_to_string(&file).map_err(|err| format!("读取 custom-layouts.json 失败：{err}"))?;
    let mut root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 custom-layouts.json 失败：{err}"))?;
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

fn find_layout<'a>(root: &'a mut Value, uuid: &str) -> Option<&'a mut Value> {
    root.get_mut("custom-layouts")?
        .as_array_mut()?
        .iter_mut()
        .find(|node| text(node.get("uuid")).eq_ignore_ascii_case(uuid))
}

/// 把新间距同步到 `applied-layouts.json` 中引用该布局的已套用条目（保持其它字段不变）。
fn sync_applied_spacing(dir: &Path, uuid: &str, spacing: i32) -> Result<(), String> {
    let file = dir.join("applied-layouts.json");
    let raw = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(format!("读取 applied-layouts.json 失败：{err}")),
    };
    let mut root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 applied-layouts.json 失败：{err}"))?;
    let mut changed = false;
    if let Some(items) = root
        .get_mut("applied-layouts")
        .and_then(|v| v.as_array_mut())
    {
        for node in items.iter_mut() {
            let Some(applied) = node
                .get_mut("applied-layout")
                .and_then(|v| v.as_object_mut())
            else {
                continue;
            };
            let matched = applied
                .get("uuid")
                .map(|u| text(Some(u)).eq_ignore_ascii_case(uuid))
                .unwrap_or(false);
            if matched {
                applied.insert("spacing".into(), Value::Number(spacing.into()));
                changed = true;
            }
        }
    }
    if changed {
        write_json(&file, &root)?;
    }
    Ok(())
}

fn write_json(file: &Path, root: &Value) -> Result<(), String> {
    let json = serde_json::to_string_pretty(root).map_err(|err| err.to_string())?;
    store::write_verified(file, &json).map_err(|err| format!("写入 {} 失败：{err}", file.display()))
}

#[cfg(test)]
#[path = "editor_data_tests.rs"]
mod tests;
