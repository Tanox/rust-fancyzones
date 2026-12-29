//! 布局编辑数据层对 `applied-layouts.json` 的同步：保存间距时同步引用条目，
//! 删除布局时清理引用该布局的已套用条目（保持未知字段与其它条目不变）。

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::json_util::text;

use super::ops::write_json;

fn read_applied(dir: &Path) -> Result<Option<Value>, String> {
    let file = dir.join("applied-layouts.json");
    let raw = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("读取 applied-layouts.json 失败：{err}")),
    };
    let root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 applied-layouts.json 失败：{err}"))?;
    Ok(Some(root))
}

fn applied_uuid(node: &Value) -> Option<String> {
    let uuid = node.get("applied-layout")?.get("uuid")?;
    Some(text(Some(uuid)))
}

/// 把新间距同步到 `applied-layouts.json` 中引用该布局的已套用条目（保持其它字段不变）。
pub(super) fn sync_applied_spacing(dir: &Path, uuid: &str, spacing: i32) -> Result<(), String> {
    let Some(mut root) = read_applied(dir)? else {
        return Ok(());
    };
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
        write_json(&dir.join("applied-layouts.json"), &root)?;
    }
    Ok(())
}

/// 删除布局后移除 `applied-layouts.json` 中引用它的已套用条目（其余字段与条目保持不变）。
pub(super) fn prune_applied(dir: &Path, uuid: &str) -> Result<(), String> {
    let Some(mut root) = read_applied(dir)? else {
        return Ok(());
    };
    let mut changed = false;
    if let Some(items) = root
        .get_mut("applied-layouts")
        .and_then(|v| v.as_array_mut())
    {
        let before = items.len();
        items.retain(|node| {
            applied_uuid(node)
                .map(|u| !u.eq_ignore_ascii_case(uuid))
                .unwrap_or(true)
        });
        changed = items.len() != before;
    }
    if changed {
        write_json(&dir.join("applied-layouts.json"), &root)?;
    }
    Ok(())
}
