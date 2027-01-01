//! settings.json / applied-layouts.json 的底层读写辅助：备份路径、整数解析与校验写盘。

use serde_json::Value;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "store_io_lock.rs"]
mod lock;
use lock::WriteLock;

/// 临时文件序号：托盘、面板与本体可能并发写同一配置，必须各自使用独立临时文件。
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

// 仅供测试注入一次临时路径故障点（线程局部，不影响其它并行测试）。
#[cfg(test)]
thread_local! {
    static FORCE_TMP: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn force_next_tmp(path: Option<PathBuf>) {
    FORCE_TMP.with(|cell| *cell.borrow_mut() = path);
}

/// 生成带进程号与递增序号的临时文件路径，避免并发写互相覆盖。
pub(crate) fn temp_path(file: &Path) -> PathBuf {
    #[cfg(test)]
    if let Some(forced) = FORCE_TMP.with(|cell| cell.borrow_mut().take()) {
        return forced;
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    PathBuf::from(format!(
        "{}.{}.{seq}.tmp",
        file.display(),
        std::process::id()
    ))
}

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

/// 用 `create_new` 新建临时文件并写入：目标已存在时失败，不跟随符号链接/不覆盖既有文件。
fn stage(tmp: &Path, text: &str) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// 写临时文件并回读校验 → 覆盖目标并回读校验（不触碰 `.bak`）。
/// 覆盖同一路径才会触发本体 FileWatcher，因此必须复制覆盖而非 rename。
pub(crate) fn replace_verified(file: &Path, text: &str) -> io::Result<()> {
    // 覆盖写全程持写互斥量；write_verified 外层已持锁时走线程内重入分支
    let _lock = WriteLock::acquire()?;
    let tmp = temp_path(file);
    let cleanup = || {
        let _ = fs::remove_file(&tmp);
    };
    if let Err(err) = stage(&tmp, text) {
        // 序号复用留下同名残留（进程号被回收后重号）：清掉后重试一次
        if err.kind() == io::ErrorKind::AlreadyExists && fs::remove_file(&tmp).is_ok() {
            if let Err(retry) = stage(&tmp, text) {
                cleanup();
                return Err(retry);
            }
        } else {
            cleanup();
            return Err(err);
        }
    }
    match fs::read_to_string(&tmp) {
        Ok(staged) if staged == text => {}
        Ok(_) => {
            cleanup();
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "临时文件回读内容不一致",
            ));
        }
        Err(err) => {
            cleanup();
            return Err(err);
        }
    }
    if let Err(err) = fs::copy(&tmp, file) {
        cleanup();
        return Err(err);
    }
    let _ = fs::remove_file(&tmp);
    match fs::read_to_string(file) {
        Ok(written) if written == text => Ok(()),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "写入后回读校验失败",
        )),
    }
}

/// 备份 → `replace_verified` 覆盖；失败时尽量从 `.bak` 还原（还原也走校验覆盖）。
/// 整个「备份 + 覆盖 + 回滚」在同一把写互斥量内完成（多进程并发写不交错）。
pub fn write_verified(file: &Path, json: &str) -> io::Result<()> {
    with_write_lock(|| {
        let bak = backup_path(file);
        let had_old = file.exists();
        if had_old {
            fs::copy(file, &bak)?;
        }
        match replace_verified(file, json) {
            Ok(()) => Ok(()),
            Err(err) => {
                if had_old {
                    if let Ok(text) = fs::read_to_string(&bak) {
                        let _ = replace_verified(file, &text);
                    }
                }
                Err(err)
            }
        }
    })?
}

/// 在配置写互斥量内执行闭包（多步写盘：备份 / 覆盖 / 回滚必须同一把锁）。
/// 同线程内可重入（`replace_verified` / `write_verified` 可安全嵌套调用）；拿锁超时返回 `Err`。
pub(crate) fn with_write_lock<T>(f: impl FnOnce() -> T) -> io::Result<T> {
    let _lock = WriteLock::acquire()?;
    Ok(f())
}

#[cfg(test)]
#[path = "store_io_tests.rs"]
mod tests;
