//! 原地覆盖安装：把暂存的新版文件逐个原子替换进当前安装目录。
//! 与整目录改名交换相比，只要求目标文件本身未被占用即可完成，
//! 也不需要在安装目录同级创建新旧目录。失败按备份回滚，保留旧版可运行。

use std::path::{Path, PathBuf};

/// 递归收集目录下的相对文件路径（排序后返回，覆盖顺序稳定）。
pub(super) fn payload_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    collect(root, Path::new(""), &mut out)?;
    out.sort();
    Ok(out)
}

fn collect(root: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let dir = root.join(rel);
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("读取新版文件失败：{e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("读取新版文件条目失败：{e}"))?;
        let name = rel.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|e| format!("读取条目类型失败：{e}"))?;
        if kind.is_dir() {
            collect(root, &name, out)?;
        } else if kind.is_file() {
            out.push(name);
        }
    }
    Ok(())
}

/// 备份将被替换的旧文件到 `backup`，再逐文件覆盖进 `app_dir`；任一文件失败按备份回滚。
/// 返回覆盖的文件数。
pub(super) fn apply(app_dir: &Path, payload: &Path, backup: &Path) -> Result<usize, String> {
    let files = payload_files(payload)?;
    if files.is_empty() {
        return Err("更新包为空，已中止覆盖".into());
    }
    let _ = std::fs::remove_dir_all(backup);
    let mut replaced: Vec<PathBuf> = Vec::with_capacity(files.len());
    for rel in &files {
        if let Err(err) = backup_one(app_dir, backup, rel) {
            let failed = restore(app_dir, backup, &replaced);
            return Err(with_rollback(err, failed));
        }
        replaced.push(rel.clone());
        if let Err(err) = replace_file(&payload.join(rel), &app_dir.join(rel)) {
            let err = format!("覆盖 {} 失败：{err}", rel.display());
            let failed = restore(app_dir, backup, &replaced);
            return Err(with_rollback(err, failed));
        }
    }
    Ok(files.len())
}

/// 把回滚失败的项并入原错误文案，避免把「回滚不完整」错报成已完全还原。
fn with_rollback(err: String, failed: Vec<String>) -> String {
    if failed.is_empty() {
        return err;
    }
    format!("{err}；且回滚不完整：{}", failed.join("；"))
}

/// 按备份还原全部载荷文件（覆盖成功但新版无法启动时使用）。
/// 回滚不完整时返回全部失败项（调用方并入回执文案）。
pub(super) fn revert(app_dir: &Path, payload: &Path, backup: &Path) -> Result<(), String> {
    let files = payload_files(payload)?;
    let failed = restore(app_dir, backup, &files);
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("回滚不完整：{}", failed.join("；")))
    }
}

/// 备份一个旧文件；旧目录里本就没有对应项（新增文件）时无需备份。
fn backup_one(app_dir: &Path, backup: &Path, rel: &Path) -> Result<(), String> {
    let target = app_dir.join(rel);
    if !target.is_file() {
        return Ok(());
    }
    let saved = backup.join(rel);
    if let Some(parent) = saved.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建备份目录失败：{e}"))?;
    }
    std::fs::copy(&target, &saved)
        .map(|_| ())
        .map_err(|e| format!("备份 {} 失败：{e}", rel.display()))
}

/// 先复制成同目录临时文件再改名覆盖，避免中途失败留下半写文件。
/// 目标仍被运行中的进程占用（改名覆盖被拒）时改走「先挪开旧文件、再放入新文件」。
fn replace_file(src: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = with_suffix(target, ".fznew");
    std::fs::copy(src, &tmp)?;
    match std::fs::rename(&tmp, target) {
        Ok(()) => Ok(()),
        Err(first) => match displaced_rename(&tmp, target) {
            Ok(()) => Ok(()),
            Err(_) => {
                let _ = std::fs::remove_file(&tmp);
                Err(first)
            }
        },
    }
}

/// 目标文件正被映像占用时的替换：Windows 允许给运行中的 exe 改名，但不允许覆盖或删除它。
/// 因此把旧文件改名挪到 `<名字>.fzold`，再把新文件放到原位置；任何一步失败都还原旧名。
fn displaced_rename(tmp: &Path, target: &Path) -> std::io::Result<()> {
    let old = free_slot(target, ".fzold");
    std::fs::rename(target, &old)?;
    match std::fs::rename(tmp, target) {
        Ok(()) => {
            // 旧映像已退出就能立刻删掉；仍在占用时留给启动后的 sweep 清理
            let _ = std::fs::remove_file(&old);
            Ok(())
        }
        Err(err) => {
            let _ = std::fs::rename(&old, target);
            Err(err)
        }
    }
}

/// 未被占用、可用来挪开旧文件的路径：`.fzold`，占用了依次退到 `.fzold-<pid>-<n>`。
fn free_slot(target: &Path, suffix: &str) -> PathBuf {
    let base = with_suffix(target, suffix);
    if !base.exists() {
        return base;
    }
    let pid = std::process::id();
    for n in 0..100 {
        let candidate = with_suffix(target, &format!("{suffix}-{pid}-{n}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    with_suffix(target, &format!("{suffix}-{pid}"))
}

/// 同目录同名的派生路径（`foo.exe` + `.fznew` → `foo.exe.fznew`）。
fn with_suffix(target: &Path, suffix: &str) -> PathBuf {
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    target.with_file_name(format!("{name}{suffix}"))
}

/// 按备份还原已覆盖的文件；备份里没有的条目说明是新增文件，删除。
/// 返回还原失败的项（空表示全部成功），由调用方决定是并入错误还是当作回滚失败。
fn restore(app_dir: &Path, backup: &Path, files: &[PathBuf]) -> Vec<String> {
    let mut failed = Vec::new();
    for rel in files {
        let target = app_dir.join(rel);
        let saved = backup.join(rel);
        if saved.is_file() {
            if let Err(err) = std::fs::copy(&saved, &target) {
                failed.push(format!("还原 {} 失败：{err}", rel.display()));
            }
        } else if let Err(err) = std::fs::remove_file(&target) {
            // 文件根本没写成功（不存在）不算回滚失败，其余错误要如实上报
            if err.kind() != std::io::ErrorKind::NotFound {
                failed.push(format!("删除新增 {} 失败：{err}", rel.display()));
            }
        }
    }
    failed
}

#[cfg(test)]
#[path = "install_win_overwrite_tests.rs"]
mod tests;
