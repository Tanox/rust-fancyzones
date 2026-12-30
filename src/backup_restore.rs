//! 恢复校验、逐文件差异清单与写入执行；任何覆盖前先写独立 `<file>.restore.bak`。

use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::backup_format::{self, BackupFile, BACKUP_FILES};
use crate::store;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffKind {
    Add,
    Overwrite,
    Skip,
}

#[derive(Clone, Debug)]
pub struct FileDiff {
    pub name: String,
    pub kind: DiffKind,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct RestorePlan {
    #[allow(dead_code)] // 保留来源路径，供诊断定位
    pub path: PathBuf,
    pub backup: BackupFile,
    pub diffs: Vec<FileDiff>,
    pub add_count: usize,
    pub overwrite_count: usize,
    pub skip_count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct RestoreSummary {
    pub applied: usize,
    pub skipped: usize,
    pub failed: usize,
    pub error: Option<String>,
    pub restore_bak: Option<PathBuf>,
}

/// 合并 settings.json：`properties` 键级合并且保留当前未知键，其它根字段以备份为准。
pub fn merge_settings(current: &Value, incoming: &Value) -> Value {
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
pub fn settings_diff_detail(current: &Value, merged: &Value) -> String {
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

fn same_json(a: &str, b: &str) -> bool {
    match (
        backup_format::canonical_json(a),
        backup_format::canonical_json(b),
    ) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// 只读校验备份并生成逐文件差异清单；校验失败时 0 写入。
pub fn validate_and_plan(path: &Path, config_dir: &Path) -> Result<RestorePlan, String> {
    let text = fs::read_to_string(path).map_err(|err| format!("读取备份失败：{err}"))?;
    let backup = backup_format::parse_backup(&text)?;
    let mut diffs = Vec::new();
    let (mut add_count, mut overwrite_count, mut skip_count) = (0, 0, 0);
    for name in BACKUP_FILES {
        let Some(entry) = backup.entries.get(name) else {
            diffs.push(FileDiff {
                name: name.into(),
                kind: DiffKind::Skip,
                detail: String::new(),
            });
            skip_count += 1;
            continue;
        };
        let current = match fs::read_to_string(config_dir.join(name)) {
            Ok(text) => Some(text),
            Err(err) if err.kind() == io::ErrorKind::NotFound => None,
            Err(err) => return Err(format!("读取当前 {name} 失败：{err}")),
        };
        let (planned, detail) = if name == "settings.json" {
            let cur: Value = current
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_else(|| Value::Object(Map::new()));
            let inc: Value =
                serde_json::from_str(&entry.content).unwrap_or_else(|_| Value::Object(Map::new()));
            let merged = merge_settings(&cur, &inc);
            let detail = settings_diff_detail(&cur, &merged);
            (
                serde_json::to_string_pretty(&merged)
                    .map_err(|e| format!("合并 settings.json 失败：{e}"))?,
                detail,
            )
        } else {
            (entry.content.clone(), String::new())
        };
        let kind = match &current {
            None => DiffKind::Add,
            Some(cur) if same_json(cur, &planned) => DiffKind::Skip,
            Some(_) => DiffKind::Overwrite,
        };
        match kind {
            DiffKind::Add => add_count += 1,
            DiffKind::Overwrite => overwrite_count += 1,
            DiffKind::Skip => skip_count += 1,
        }
        diffs.push(FileDiff {
            name: name.into(),
            kind,
            detail,
        });
    }
    Ok(RestorePlan {
        path: path.to_path_buf(),
        backup,
        diffs,
        add_count,
        overwrite_count,
        skip_count,
    })
}

#[path = "backup_restore_apply.rs"]
mod apply;
pub use apply::apply_plan;

#[cfg(test)]
#[path = "backup_restore_tests.rs"]
mod tests;
