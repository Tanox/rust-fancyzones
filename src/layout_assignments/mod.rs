//! macOS 吸附后端的布局绑定存储：显示器 → 布局分区（`macos-layouts.json`）。
//! 与 Windows 本体无关，独立文件；同样采用 `.bak` 备份 + `.tmp` 临时文件 + `fs::copy` 覆盖，
//! 写后回读校验。全平台编译，非 macOS 目标暂无调用方（允许 dead_code）。

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::backend::ZoneRect;
use crate::store;

#[path = "format.rs"]
mod format;
pub use format::{parse_list, serialize_list};

const FILE_NAME: &str = "macos-layouts.json";

/// 一条显示器布局绑定。
#[derive(Clone, Debug)]
pub struct Assignment {
    pub display_id: String,
    pub display_name: String,
    pub layout_uuid: String,
    pub layout_name: String,
    pub zones: Vec<ZoneRect>,
}

pub fn file() -> PathBuf {
    store::config_dir().join(FILE_NAME)
}

fn backup_file() -> PathBuf {
    store::backup_path(&file())
}

/// 读取全部绑定；主文件损坏时优先从 `.bak` 恢复并走校验写层，双损坏返回空列表。
pub fn load_all() -> Vec<Assignment> {
    try_load_all().unwrap_or_default()
}

/// 读取全部绑定；主文件损坏且无有效备份时返回错误（供写入前拒绝覆盖）。
fn try_load_all() -> Result<Vec<Assignment>, String> {
    let file = file();
    match fs::read_to_string(&file) {
        Ok(raw) => match parse_list(&raw) {
            Some(list) => Ok(list),
            None => recover_from_backup(&file, "macos-layouts.json 解析失败"),
        },
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(format!("读取 {FILE_NAME} 失败：{err}")),
    }
}

/// 从 `.bak` 恢复完整列表：备份必须能严格解析，写回统一走 `store::replace_verified`。
fn recover_from_backup(file: &std::path::Path, reason: &str) -> Result<Vec<Assignment>, String> {
    let bak = backup_file();
    let text = fs::read_to_string(&bak)
        .map_err(|_| format!("{reason}，且没有可用的备份：{}", bak.display()))?;
    let list = parse_list(&text).ok_or_else(|| format!("{reason}，备份也解析失败"))?;
    store::replace_verified(file, &text).map_err(|e| format!("从备份恢复失败：{e}"))?;
    Ok(list)
}

/// 把绑定写入配置目录；同显示器已有条目则替换，其余保留。
/// 现有文件损坏且无法从备份恢复时拒绝整表覆盖，避免静默丢失其它显示器绑定。
pub fn assign(assignment: &Assignment) -> Result<(), String> {
    let dir = store::config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let file = file();
    let mut list = try_load_all().map_err(|e| format!("拒绝覆盖现有绑定：{e}"))?;
    upsert(&mut list, assignment.clone());
    let json = serialize_list(&list);
    store::write_verified(&file, &json).map_err(|e| format!("写入 {FILE_NAME} 失败：{e}"))?;

    let saved = fs::read_to_string(&file).ok().and_then(|t| parse_list(&t));
    let verified = saved
        .as_ref()
        .map(|saved| {
            saved.len() == list.len()
                && saved.iter().any(|item| assignments_equal(item, assignment))
        })
        .unwrap_or(false);
    if verified {
        return Ok(());
    }
    // 回滚：备份文本先严格校验，再走校验写层；没有有效备份时删除损坏文件
    let restored = fs::read_to_string(backup_file())
        .ok()
        .filter(|text| parse_list(text).is_some())
        .map(|text| store::replace_verified(&file, &text).is_ok())
        .unwrap_or(false);
    if !restored {
        let _ = fs::remove_file(&file);
    }
    Err("写入后校验失败，已从备份恢复".into())
}

fn assignments_equal(a: &Assignment, b: &Assignment) -> bool {
    let same_zone = |x: &ZoneRect, y: &ZoneRect| {
        (x.left - y.left).abs() < 1e-4
            && (x.top - y.top).abs() < 1e-4
            && (x.right - y.right).abs() < 1e-4
            && (x.bottom - y.bottom).abs() < 1e-4
    };
    a.display_id == b.display_id
        && a.display_name == b.display_name
        && a.layout_uuid == b.layout_uuid
        && a.layout_name == b.layout_name
        && a.zones.len() == b.zones.len()
        && a.zones.iter().zip(&b.zones).all(|(x, y)| same_zone(x, y))
}

/// 查询某显示器当前绑定的布局。
pub fn find_for_display(display_id: &str) -> Option<Assignment> {
    load_all()
        .into_iter()
        .find(|item| item.display_id == display_id)
}

pub fn upsert(list: &mut Vec<Assignment>, assignment: Assignment) {
    match list
        .iter_mut()
        .find(|item| item.display_id == assignment.display_id)
    {
        Some(existing) => *existing = assignment,
        None => list.push(assignment),
    }
}

#[cfg(test)]
mod tests;
