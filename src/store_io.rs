//! settings.json 的底层读写辅助：备份路径、整数解析与校验写盘。

use serde_json::Value;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn backup_path(file: &Path) -> PathBuf {
    PathBuf::from(format!("{}.bak", file.display()))
}

/// JSON 数值/字符串转 i32：超出范围一律回退，禁止 `as i32` 静默截断。
pub fn value_to_int(value: &Value) -> Option<i32> {
    match value {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i32::try_from(i).ok()
            } else {
                n.as_f64()
                    .filter(|f| {
                        f.fract() == 0.0 && *f >= f64::from(i32::MIN) && *f <= f64::from(i32::MAX)
                    })
                    .map(|f| f as i32)
            }
        }
        Value::String(s) => s.trim().parse::<i32>().ok(),
        _ => None,
    }
}

/// 备份 → 写临时文件并校验 → 覆盖主文件并校验；失败时尽量从 `.bak` 还原。
pub fn write_verified(file: &Path, json: &str) -> io::Result<()> {
    let bak = backup_path(file);
    let had_old = file.exists();
    if had_old {
        fs::copy(file, &bak)?;
    }
    let tmp = PathBuf::from(format!("{}.tmp", file.display()));
    let cleanup = |restore: bool| {
        let _ = fs::remove_file(&tmp);
        if restore && had_old {
            let _ = fs::copy(&bak, file);
        }
    };
    if let Err(err) = fs::write(&tmp, json) {
        cleanup(false);
        return Err(err);
    }
    match fs::read_to_string(&tmp) {
        Ok(staged) if staged == json => {}
        Ok(_) => {
            cleanup(false);
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "临时文件回读内容不一致",
            ));
        }
        Err(err) => {
            cleanup(false);
            return Err(err);
        }
    }
    if let Err(err) = fs::copy(&tmp, file) {
        cleanup(true);
        return Err(err);
    }
    let _ = fs::remove_file(&tmp);
    match fs::read_to_string(file) {
        Ok(written) if written == json => Ok(()),
        _ => {
            cleanup(true);
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "写入后回读校验失败，已从备份恢复",
            ))
        }
    }
}
