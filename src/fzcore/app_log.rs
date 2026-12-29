//! 诊断日志：写入配置目录 `Logs\rust-rust-fancyzones-core.log`。

use std::io::Write;

use crate::store;

const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// 写一行诊断日志到配置目录 `Logs\rust-rust-fancyzones-core.log`（失败静默，不影响功能）。
/// 超过 1 MiB 时轮转为 `.old`，避免长期运行无限增长。
pub fn log(message: &str) {
    let dir = store::config_dir().join("Logs");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("rust-rust-fancyzones-core.log");
    let too_big = std::fs::metadata(&path)
        .map(|m| m.len() >= MAX_LOG_BYTES)
        .unwrap_or(false);
    if too_big {
        let old = dir.join("rust-rust-fancyzones-core.log.old");
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(&path, &old);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(file, "[{}] {message}", std::process::id());
    }
}
