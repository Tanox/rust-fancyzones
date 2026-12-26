//! 更新下载 HTTP 抽象：Windows 用 WinHTTP，macOS/Linux 用系统 curl。

use std::path::Path;

#[cfg(windows)]
#[path = "http_win.rs"]
mod imp;
#[cfg(not(windows))]
#[path = "http_unix.rs"]
mod imp;

pub fn get_text(url: &str) -> Result<String, String> {
    validate_url(url)?;
    imp::get_text(url)
}

/// 下载到 `dest`；`progress(done, total)` 返回 false 表示取消（返回 `CANCELLED`）。
pub fn download(
    url: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    validate_url(url)?;
    imp::download(url, dest, progress)
}

fn validate_url(url: &str) -> Result<(), String> {
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(())
    } else {
        Err(format!("不支持的更新地址：{url}"))
    }
}
