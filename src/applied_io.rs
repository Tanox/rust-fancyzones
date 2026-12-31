//! applied-layouts.json 的路径、备份、解析与恢复。

use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::store;

pub fn applied_file() -> PathBuf {
    store::config_dir().join("applied-layouts.json")
}

pub fn backup_file() -> PathBuf {
    store::backup_path(&applied_file())
}

/// 手动把 `.bak` 恢复到 applied-layouts.json（备份本身必须先能解析）。
pub fn restore_backup() -> Result<String, String> {
    let file = applied_file();
    let bak = backup_file();
    if !bak.exists() {
        return Err(format!("没有备份文件：{}", bak.display()));
    }
    let bak_text = fs::read_to_string(&bak).map_err(|e| format!("读取备份失败：{e}"))?;
    parse_root(&bak_text).map_err(|e| format!("备份文件也解析不了：{e}"))?;
    store::replace_verified(&file, &bak_text).map_err(|e| format!("恢复备份失败：{e}"))?;
    Ok(format!("已从备份恢复 {}", file.display()))
}

/// 恢复写回 applied-layouts.json：校验后写 `.tmp` 再 `fs::copy` 同路径覆盖以触发 FileWatcher，
/// 禁止 `rename` 替换（同路径覆盖是本体热加载的前提），且不触碰日常 `.bak`。
// 仅备份恢复写层（`backup_restore_apply`）使用，非 Windows 释放构建下无调用方。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn apply_restored(file: &Path, text: &str) -> io::Result<()> {
    parse_root(text).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    store::replace_verified(file, text)
}

pub fn parse_root(text: &str) -> Result<Value, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if !root.is_object() {
        return Err("根节点不是对象".into());
    }
    if let Some(arr) = root.get("applied-layouts") {
        if !arr.is_array() {
            return Err("applied-layouts 不是数组".into());
        }
    }
    Ok(root)
}

/// 读取 applied-layouts.json；文件坏了就先从 `.bak` 恢复，没备份就报错（不覆盖坏文件）。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn load_or_restore() -> Result<Value, String> {
    let file = applied_file();
    if !file.exists() {
        let mut map = Map::new();
        map.insert("applied-layouts".into(), Value::Array(Vec::new()));
        return Ok(Value::Object(map));
    }
    let raw =
        fs::read_to_string(&file).map_err(|e| format!("读取 applied-layouts.json 失败：{e}"))?;
    match parse_root(&raw) {
        Ok(root) => Ok(root),
        Err(err) => {
            let bak = backup_file();
            if !bak.exists() {
                return Err(format!(
                    "applied-layouts.json 解析失败（{err}），且没有备份可恢复"
                ));
            }
            let bak_text = fs::read_to_string(&bak).map_err(|e| format!("读取备份失败：{e}"))?;
            let root = parse_root(&bak_text)
                .map_err(|e| format!("备份也解析失败（{e}），当前文件（{err}）保持原样"))?;
            store::replace_verified(&file, &bak_text)
                .map_err(|e| format!("从备份恢复失败：{e}"))?;
            Ok(root)
        }
    }
}
