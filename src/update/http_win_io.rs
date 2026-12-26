//! WinHTTP 文本获取与文件下载入口。

use std::fs::File;
use std::io::Write;
use std::path::Path;

use super::super::super::MAX_ARCHIVE_BYTES;
use super::fetch;

const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

pub fn get_text(url: &str) -> Result<String, String> {
    let mut data = Vec::new();
    fetch(
        url,
        MAX_TEXT_BYTES as u64,
        |chunk| {
            if data.len() + chunk.len() > MAX_TEXT_BYTES {
                return Err("更新信息响应过大".into());
            }
            data.extend_from_slice(chunk);
            Ok(())
        },
        |_, _| true,
    )?;
    String::from_utf8(data).map_err(|e| format!("更新信息不是有效 UTF-8：{e}"))
}

pub fn download(
    url: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    let mut file = File::create(dest).map_err(|e| format!("无法创建下载文件：{e}"))?;
    let result = fetch(
        url,
        MAX_ARCHIVE_BYTES,
        |chunk| {
            file.write_all(chunk)
                .map_err(|e| format!("写入下载文件失败：{e}"))
        },
        progress,
    );
    drop(file);
    if let Err(err) = result {
        let _ = std::fs::remove_file(dest);
        return Err(err);
    }
    Ok(())
}
