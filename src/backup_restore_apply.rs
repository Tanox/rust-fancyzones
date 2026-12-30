//! 恢复写入执行：先写 `<file>.restore.bak`，再按文件类型走对应写层；失败立即停止。

use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::applied_io;
use crate::store::{self, Store};

use super::{merge_settings, DiffKind, RestorePlan, RestoreSummary};

/// 执行差异清单；`confirmed=false` 时直接返回且 0 写入。任一失败立即停止并给出 `.restore.bak` 路径。
pub fn apply_plan(plan: &RestorePlan, config_dir: &Path, confirmed: bool) -> RestoreSummary {
    let mut summary = RestoreSummary::default();
    if !confirmed {
        summary.skipped = plan.diffs.len();
        return summary;
    }
    for (index, diff) in plan.diffs.iter().enumerate() {
        if diff.kind == DiffKind::Skip {
            summary.skipped += 1;
            continue;
        }
        let remaining = plan.diffs.len() - index - 1;
        let Some(entry) = plan.backup.entries.get(&diff.name) else {
            summary.skipped += 1 + remaining;
            continue;
        };
        let target = config_dir.join(&diff.name);
        let current = match fs::read_to_string(&target) {
            Ok(text) => Some(text),
            Err(err) if err.kind() == io::ErrorKind::NotFound => None,
            Err(err) => {
                summary.failed += 1;
                summary.skipped += remaining;
                summary.error = Some(format!("读取 {} 失败：{err}", target.display()));
                return summary;
            }
        };
        let bak = PathBuf::from(format!("{}.restore.bak", target.display()));
        if let Some(cur) = &current {
            if let Err(err) = fs::write(&bak, cur) {
                summary.failed += 1;
                summary.skipped += remaining;
                summary.error = Some(format!("写入恢复前备份 {} 失败：{err}", bak.display()));
                return summary;
            }
            summary.restore_bak = Some(bak.clone());
        }
        if let Err(err) = write_entry(&diff.name, &target, current.as_deref(), &entry.content) {
            summary.failed += 1;
            summary.skipped += remaining;
            summary.error = Some(format!(
                "写入 {} 失败：{err}；已保留恢复前备份 {}",
                target.display(),
                bak.display()
            ));
            return summary;
        }
        summary.applied += 1;
    }
    summary
}

fn write_entry(
    name: &str,
    target: &Path,
    current: Option<&str>,
    incoming: &str,
) -> Result<(), String> {
    match name {
        "settings.json" => {
            let cur: Value = current
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_else(|| Value::Object(Map::new()));
            let inc: Value = serde_json::from_str(incoming)
                .map_err(|err| format!("settings.json 内容无效：{err}"))?;
            let text = serde_json::to_string(&merge_settings(&cur, &inc))
                .map_err(|err| err.to_string())?;
            Store::from_text(&text)
                .ok_or_else(|| "合并后的 settings.json 无法解析".to_string())?
                .save_to(target)
                .map_err(|err| err.to_string())
        }
        "applied-layouts.json" => {
            applied_io::apply_restored(target, incoming).map_err(|e| e.to_string())
        }
        _ => store::write_verified(target, incoming).map_err(|e| e.to_string()),
    }
}
