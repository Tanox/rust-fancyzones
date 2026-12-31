//! 恢复校验、逐文件差异清单与写入执行；任何覆盖前先写独立 `<file>.restore.bak`。

// 恢复 UI 仅 Windows 消费；非 Windows 下本模块只被单元测试引用。
#![cfg_attr(not(windows), allow(dead_code))]

use serde_json::Value;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::backup_format::{self, BackupFile, BACKUP_FILES};

#[path = "backup_restore_merge.rs"]
mod merge;
use merge::{merge_settings, same_json, settings_diff_detail};

/// 备份文件体积上限（32 MB），防止超大文件拖垮面板。
pub const MAX_BACKUP_BYTES: u64 = 32 * 1024 * 1024;
/// 确认后配置发生变化的统一中止提示。
pub const TOCTOU_ERROR: &str = "配置在确认后已变化，已中止恢复，请重新选择并确认";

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
    /// 确认时的当前文件内容（`None` 表示当时不存在），写入前 preflight 逐项复核
    pub confirmed_content: Option<String>,
    /// 确认时算出的最终写入文本；`Skip` 或备份缺项时为 `None`
    pub planned_text: Option<String>,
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

/// 读取可选配置文件；不存在返回 `None`，其它 IO 错误原样返回。
pub(super) fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// 只读校验备份并生成逐文件差异清单；校验失败时 0 写入。
pub fn validate_and_plan(path: &Path, config_dir: &Path) -> Result<RestorePlan, String> {
    let meta = fs::metadata(path).map_err(|err| format!("读取备份失败：{err}"))?;
    if meta.len() > MAX_BACKUP_BYTES {
        return Err(format!(
            "备份文件超过 {} MB 上限（{} 字节），已拒绝导入",
            MAX_BACKUP_BYTES / (1024 * 1024),
            meta.len()
        ));
    }
    let text = fs::read_to_string(path).map_err(|err| format!("读取备份失败：{err}"))?;
    let backup = backup_format::parse_backup(&text)?;
    let mut diffs = Vec::new();
    let (mut add_count, mut overwrite_count, mut skip_count) = (0, 0, 0);
    for name in BACKUP_FILES {
        let current = read_optional(&config_dir.join(name))
            .map_err(|err| format!("读取当前 {name} 失败：{err}"))?;
        let Some(entry) = backup.entries.get(name) else {
            diffs.push(FileDiff {
                name: name.into(),
                kind: DiffKind::Skip,
                detail: String::new(),
                confirmed_content: current,
                planned_text: None,
            });
            skip_count += 1;
            continue;
        };
        let planned = planned_text(name, current.as_deref(), &entry.content)?;
        let detail = if name == "settings.json" && current.is_some() {
            let cur: Value = serde_json::from_str(current.as_deref().unwrap_or("{}"))
                .map_err(|_| "当前 settings.json 已损坏".to_string())?;
            let merged: Value = serde_json::from_str(&planned)
                .map_err(|err| format!("合并 settings.json 失败：{err}"))?;
            settings_diff_detail(&cur, &merged)
        } else {
            String::new()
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
            confirmed_content: current,
            planned_text: Some(planned),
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

/// 计算确认时的最终写入文本：仅 `settings.json` 需与当前内容键级合并。
fn planned_text(name: &str, current: Option<&str>, incoming: &str) -> Result<String, String> {
    if name != "settings.json" {
        return Ok(incoming.to_string());
    }
    let cur: Value = match current {
        None => Value::Object(serde_json::Map::new()),
        Some(text) => serde_json::from_str(text).map_err(|_| {
            "当前 settings.json 已损坏，请先从 settings.json.bak 恢复，再重新导入备份（已拒绝合并）"
                .to_string()
        })?,
    };
    let inc: Value = serde_json::from_str(incoming)
        .map_err(|err| format!("备份内 settings.json 内容无效：{err}"))?;
    let merged = merge_settings(&cur, &inc);
    serde_json::to_string_pretty(&merged).map_err(|e| format!("合并 settings.json 失败：{e}"))
}

#[path = "backup_restore_apply.rs"]
mod apply;
// 仅 Windows 的恢复 UI（`ui_backup_restore`）消费该导出；非 Windows 只有单元测试用到，
// 若不门控会在非 Windows 构建报 `unused import`。
#[cfg(any(windows, test))]
pub use apply::apply_plan;

#[cfg(test)]
#[path = "backup_restore_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "backup_restore_tests_add.rs"]
mod tests_add;
#[cfg(test)]
#[path = "backup_restore_tests_apply.rs"]
mod tests_apply;
#[cfg(test)]
#[path = "backup_restore_tests_isolated.rs"]
mod tests_isolated;
