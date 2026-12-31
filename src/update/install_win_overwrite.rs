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
            restore(app_dir, backup, &replaced);
            return Err(err);
        }
        replaced.push(rel.clone());
        if let Err(err) = replace_file(&payload.join(rel), &app_dir.join(rel)) {
            restore(app_dir, backup, &replaced);
            return Err(format!("覆盖 {} 失败：{err}", rel.display()));
        }
    }
    Ok(files.len())
}

/// 按备份还原全部载荷文件（覆盖成功但新版无法启动时使用）。
pub(super) fn revert(app_dir: &Path, payload: &Path, backup: &Path) -> Result<(), String> {
    let files = payload_files(payload)?;
    restore(app_dir, backup, &files);
    Ok(())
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
fn replace_file(src: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = target.with_file_name(format!("{name}.fznew"));
    std::fs::copy(src, &tmp)?;
    match std::fs::rename(&tmp, target) {
        Ok(()) => Ok(()),
        Err(err) => {
            let _ = std::fs::remove_file(&tmp);
            Err(err)
        }
    }
}

/// 按备份还原已覆盖的文件；备份里没有的条目说明是新增文件，删除。
fn restore(app_dir: &Path, backup: &Path, files: &[PathBuf]) {
    for rel in files {
        let target = app_dir.join(rel);
        let saved = backup.join(rel);
        if saved.is_file() {
            let _ = std::fs::copy(&saved, &target);
        } else {
            let _ = std::fs::remove_file(&target);
        }
    }
}

#[cfg(test)]
#[path = "install_win_overwrite_tests.rs"]
mod tests;
