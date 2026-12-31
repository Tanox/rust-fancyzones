//! 恢复写入执行：preflight 防 TOCTOU → 写 `<file>.restore.bak` → 按写层落盘 → 失败回滚。
//! 预检、逐文件写入与回滚全程在同一把配置写互斥量内（`store::with_write_lock`）；
//! 任一文件写入失败时，先回滚当前文件，再逆序回滚本次已成功写入的更早文件。

// 恢复 UI 仅 Windows 消费；非 Windows 下本模块只被单元测试引用。
#![cfg_attr(not(windows), allow(dead_code))]

use std::fs;
use std::path::{Path, PathBuf};

use crate::applied_io;
use crate::store::{self, Store};

use super::{read_optional, DiffKind, RestorePlan, RestoreSummary, TOCTOU_ERROR};

/// 执行差异清单；`confirmed=false` 时直接返回且 0 写入。
/// 任一失败立即停止并回滚：当前文件 + 本次已写的更早文件（逆序）。
pub fn apply_plan(plan: &RestorePlan, config_dir: &Path, confirmed: bool) -> RestoreSummary {
    if !confirmed {
        return RestoreSummary {
            skipped: plan.diffs.len(),
            ..RestoreSummary::default()
        };
    }
    store::with_write_lock(|| apply_plan_locked(plan, config_dir)).unwrap_or_else(|err| {
        RestoreSummary {
            failed: 1,
            skipped: plan.diffs.len(),
            error: Some(format!("等待配置写互斥量超时：{err}")),
            ..RestoreSummary::default()
        }
    })
}

/// 持锁执行：预检确认后内容未变（TOCTOU）→ 逐文件写 `.restore.bak` 与目标 → 记录已写文件。
fn apply_plan_locked(plan: &RestorePlan, config_dir: &Path) -> RestoreSummary {
    let mut summary = RestoreSummary::default();
    // 写入前统一比对确认时的内容，任何变化都 0 写入中止
    for diff in &plan.diffs {
        let target = config_dir.join(&diff.name);
        let current = match read_optional(&target) {
            Ok(text) => text,
            Err(err) => {
                summary.failed = 1;
                // 预检阶段 0 写入：失败项各计 1 个 failed，其余全部算 skipped
                summary.skipped = plan.diffs.len() - 1;
                summary.error = Some(format!("读取 {} 失败：{err}", target.display()));
                return summary;
            }
        };
        if current != diff.confirmed_content {
            summary.failed = 1;
            summary.skipped = plan.diffs.len() - 1;
            summary.error = Some(TOCTOU_ERROR.into());
            return summary;
        }
    }
    // 本次已成功写入的文件：`Some(bak)` 用 `.restore.bak` 还原；`None` 表示确认时文件不存在
    //（新增），回滚即删除。失败时逆序回滚。
    let mut applied: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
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
                // 本文件尚未写入，但更早已写好的文件必须一并回滚，不留半套恢复结果
                let mut msg = format!("写入恢复前备份 {} 失败：{err}", bak.display());
                rollback(&applied, &mut msg);
                summary.error = Some(msg);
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
            let mut msg = failure_message(&target, &err, &bak, bak_written);
            rollback(&applied, &mut msg);
            summary.error = Some(msg);
            return summary;
        }
        // 无论有没有备份都要登记：新增文件没有 `.restore.bak`，回滚靠删除
        applied.push((target, bak_written.then_some(bak)));
        summary.applied += 1;
    }
    summary
}

/// 逆序回滚本次已写入的文件：有 `.restore.bak` 的按备份还原，新增文件（`None`）删除；
/// 每项结果追加进失败文案。
fn rollback(applied: &[(PathBuf, Option<PathBuf>)], msg: &mut String) {
    for (target, bak) in applied.iter().rev() {
        let Some(bak) = bak else {
            match fs::remove_file(target) {
                Ok(()) => msg.push_str(&format!("；已删除新增文件 {}", target.display())),
                Err(err) => {
                    msg.push_str(&format!("；删除新增文件 {} 失败：{err}", target.display()))
                }
            }
            continue;
        };
        match fs::read_to_string(bak) {
            Ok(cur) => match store::replace_verified(target, &cur) {
                Ok(()) => msg.push_str(&format!("；已回滚 {}", target.display())),
                Err(err) => msg.push_str(&format!("；回滚 {} 失败：{err}", target.display())),
            },
            Err(err) => msg.push_str(&format!(
                "；读取 {} 失败，无法回滚 {}：{err}",
                bak.display(),
                target.display()
            )),
        }
    }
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
