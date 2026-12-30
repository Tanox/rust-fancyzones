//! 恢复写入执行：preflight 防 TOCTOU → 写 `<file>.restore.bak` → 按写层落盘 → 失败回滚。

use std::fs;
use std::path::{Path, PathBuf};

use crate::applied_io;
use crate::store::{self, Store};

use super::{read_optional, DiffKind, RestorePlan, RestoreSummary, TOCTOU_ERROR};

/// 执行差异清单；`confirmed=false` 时直接返回且 0 写入。
/// 任一失败立即停止并回滚当前文件；仅 `.restore.bak` 确实生成后才在文案中提及。
pub fn apply_plan(plan: &RestorePlan, config_dir: &Path, confirmed: bool) -> RestoreSummary {
    let mut summary = RestoreSummary::default();
    if !confirmed {
        summary.skipped = plan.diffs.len();
        return summary;
    }
    // 写入前统一比对确认时的内容，任何变化都 0 写入中止
    for (index, diff) in plan.diffs.iter().enumerate() {
        let target = config_dir.join(&diff.name);
        let current = match read_optional(&target) {
            Ok(text) => text,
            Err(err) => {
                summary.failed = 1;
                summary.skipped = plan.diffs.len() - index - 1;
                summary.error = Some(format!("读取 {} 失败：{err}", target.display()));
                return summary;
            }
        };
        if current != diff.confirmed_content {
            summary.failed = 1;
            summary.skipped = plan.diffs.len() - index - 1;
            summary.error = Some(TOCTOU_ERROR.into());
            return summary;
        }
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
        let current = diff.confirmed_content.clone();
        let bak = PathBuf::from(format!("{}.restore.bak", target.display()));
        let bak_written = if let Some(cur) = &current {
            if let Err(err) = store::replace_verified(&bak, cur) {
                summary.failed += 1;
                summary.skipped += remaining;
                summary.error = Some(format!("写入恢复前备份 {} 失败：{err}", bak.display()));
                return summary;
            }
            summary.restore_bak = Some(bak.clone());
            true
        } else {
            false
        };
        let planned = diff.planned_text.as_deref().unwrap_or(&entry.content);
        if let Err(err) = write_entry(&diff.name, &target, planned) {
            summary.failed += 1;
            summary.skipped += remaining;
            summary.error = Some(failure_message(&target, &err, &bak, bak_written));
            return summary;
        }
        summary.applied += 1;
    }
    summary
}

/// 组装失败提示；回滚成功时附上 `.restore.bak` 路径，回滚失败时两个错误都保留。
pub(super) fn failure_message(target: &Path, err: &str, bak: &Path, bak_written: bool) -> String {
    let mut msg = format!("写入 {} 失败：{err}", target.display());
    if !bak_written {
        return msg;
    }
    match fs::read_to_string(bak) {
        Ok(cur) => match store::replace_verified(target, &cur) {
            Ok(()) => msg.push_str(&format!(
                "；已回滚到确认时内容，已保留恢复前备份 {}",
                bak.display()
            )),
            Err(rollback) => msg.push_str(&format!(
                "；回滚 {} 也失败：{rollback}；原写入错误：{err}",
                target.display()
            )),
        },
        Err(read_err) => msg.push_str(&format!(
            "；读取恢复前备份 {} 失败：{read_err}；原写入错误：{err}",
            bak.display()
        )),
    }
    msg
}

/// 按文件类型走对应写层；`planned` 已是确认时算好的最终文本，不再二次合并。
fn write_entry(name: &str, target: &Path, planned: &str) -> Result<(), String> {
    match name {
        "settings.json" => Store::from_text(planned)
            .ok_or_else(|| "合并后的 settings.json 无法解析".to_string())?
            .save_to(target)
            .map_err(|err| err.to_string()),
        "applied-layouts.json" => {
            applied_io::apply_restored(target, planned).map_err(|e| e.to_string())
        }
        _ => store::write_verified(target, planned).map_err(|e| e.to_string()),
    }
}
