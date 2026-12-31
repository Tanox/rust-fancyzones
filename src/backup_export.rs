//! 备份导出与历史备份列表：默认目录 `<config_dir>/backups/`，命名去重，列表按时间倒序只读。

// 备份/恢复 UI 仅 Windows 消费；非 Windows 下这些模块只被单元测试引用，
// 整模块放行 dead_code，避免 clippy -D warnings 在非 Windows 目标上失败。
#![cfg_attr(not(windows), allow(dead_code))]

use std::fs;
use std::path::{Path, PathBuf};

use crate::backup_format::{build_backup, local_stamp, BACKUP_FILES};
use crate::store;

pub const BACKUP_PREFIX: &str = "fancyzones-backup-v1-";

/// 历史备份信息（只读列表：文件名 / 时间 / 应用版本）。
#[derive(Clone, Debug)]
pub struct BackupInfo {
    pub path: PathBuf,
    pub name: String,
    pub created_at: String,
    pub app_version: String,
}

pub fn backup_dir() -> PathBuf {
    store::config_dir().join("backups")
}

/// 默认文件名 `fancyzones-backup-v1-YYYYMMDD-HHMMSS.json`。
pub fn default_name() -> String {
    format!("{BACKUP_PREFIX}{}.json", local_stamp())
}

/// 在备份目录内找空闲文件名；重名追加 `-2` / `-3`，不设上限。
pub fn next_free_path() -> PathBuf {
    next_free_path_in(&backup_dir())
}

pub fn next_free_path_in(dir: &Path) -> PathBuf {
    let stem = default_name().trim_end_matches(".json").to_string();
    let mut candidate = dir.join(format!("{stem}.json"));
    let mut suffix = 2u32;
    while candidate.exists() {
        candidate = dir.join(format!("{stem}-{suffix}.json"));
        suffix += 1;
    }
    candidate
}

/// 生成备份并写入 `dest`；覆盖已有文件时先留 `<dest>.bak`，失败则从 `.bak` 还原。
/// 备份与覆盖在同一把写互斥量内完成（同线程内可重入，允许外层已持锁）。
pub fn export_to(config_dir: &Path, dest: &Path, app_version: &str) -> Result<PathBuf, String> {
    let json = build_backup(config_dir, app_version)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("创建备份目录失败：{err}"))?;
    }
    let write = || -> Result<(), String> {
        let bak = store::backup_path(dest);
        let had_old = dest.exists();
        if had_old {
            fs::copy(dest, &bak).map_err(|err| format!("备份已有文件失败：{err}"))?;
        }
        if let Err(err) = store::replace_verified(dest, &json) {
            if had_old {
                if let Ok(old) = fs::read_to_string(&bak) {
                    let _ = store::replace_verified(dest, &old);
                }
            }
            return Err(format!("写入备份失败：{err}"));
        }
        Ok(())
    };
    store::with_write_lock(write).map_err(|err| format!("等待配置写互斥量超时：{err}"))??;
    Ok(dest.to_path_buf())
}

/// 按时间倒序列出默认目录内的历史备份；目录不存在时返回空列表。
pub fn list_backups() -> Vec<BackupInfo> {
    list_backups_in(&backup_dir())
}

pub fn list_backups_in(dir: &Path) -> Vec<BackupInfo> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.starts_with(BACKUP_PREFIX) || !name.ends_with(".json") || !path.is_file() {
            continue;
        }
        let (created_at, app_version) = read_header(&path);
        let name = name.to_string();
        list.push(BackupInfo {
            path,
            name,
            created_at,
            app_version,
        });
    }
    list.sort_by(|a, b| {
        (stamp_of(&b.name), seq_of(&b.name)).cmp(&(stamp_of(&a.name), seq_of(&a.name)))
    });
    list
}

fn read_header(path: &Path) -> (String, String) {
    let Ok(text) = fs::read_to_string(path) else {
        return (String::new(), String::new());
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return (String::new(), String::new());
    };
    let pick = |key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    (pick("created_at"), pick("app_version"))
}

/// 文件名中的 `YYYYMMDD-HHMMSS` 部分，用于稳定倒序。
fn stamp_of(name: &str) -> String {
    let body = name.strip_prefix(BACKUP_PREFIX).unwrap_or(name);
    body.get(..15).unwrap_or(body).to_string()
}

/// 同秒重名时取 `-2` / `-3` 序号，保证较新的副本排在前面。
fn seq_of(name: &str) -> u32 {
    let body = name
        .strip_prefix(BACKUP_PREFIX)
        .unwrap_or(name)
        .trim_end_matches(".json");
    body.split('-')
        .next_back()
        .and_then(|s| if s.len() <= 3 { s.parse().ok() } else { None })
        .unwrap_or(1)
}

/// 比较点分版本号；无法解析时退化为字符串比较。
pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    let a: Vec<u64> = candidate
        .split('.')
        .filter_map(|p| p.parse().ok())
        .collect();
    let b: Vec<u64> = current.split('.').filter_map(|p| p.parse().ok()).collect();
    if !a.is_empty() && !b.is_empty() {
        for i in 0..a.len().max(b.len()) {
            let (x, y) = (
                a.get(i).copied().unwrap_or(0),
                b.get(i).copied().unwrap_or(0),
            );
            if x != y {
                return x > y;
            }
        }
        return false;
    }
    candidate > current
}

/// 供导出交互提示的 6 项清单文本。
pub fn managed_files_text() -> String {
    BACKUP_FILES.join("、")
}
