//! macOS/Linux HTTP 实现：调用系统自带的 curl（不引入新依赖）。

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use super::super::{CANCELLED, MAX_ARCHIVE_BYTES};

const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

pub fn get_text(url: &str) -> Result<String, String> {
    let proto = super::curl_protocol_args(super::insecure_http_allowed());
    let output = Command::new("curl")
        .args(proto)
        .args([
            "-fsSL",
            "--connect-timeout",
            "20",
            "--max-time",
            "60",
            "--max-filesize",
            "16777216",
            "--",
            url,
        ])
        .output()
        .map_err(|e| format!("无法运行 curl：{e}"))?;
    if !output.status.success() {
        return Err(format!(
            "请求更新信息失败：{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    if output.stdout.len() > MAX_TEXT_BYTES {
        return Err("更新信息响应过大".into());
    }
    String::from_utf8(output.stdout).map_err(|e| format!("更新信息不是有效 UTF-8：{e}"))
}

pub fn download(
    url: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    let max_size = MAX_ARCHIVE_BYTES.to_string();
    let proto = super::curl_protocol_args(super::insecure_http_allowed());
    let mut child = Command::new("curl")
        .args(proto)
        .args([
            "-fsSL",
            "--connect-timeout",
            "20",
            "--max-time",
            "1800",
            "--max-filesize",
            max_size.as_str(),
            "--",
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法运行 curl：{e}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "无法读取 curl 输出".to_string())?;
    let mut file = std::fs::File::create(dest).map_err(|e| format!("无法创建下载文件：{e}"))?;
    if !progress(0, 0) {
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_file(dest);
        return Err(CANCELLED.into());
    }
    let mut buf = [0u8; 65536];
    let mut done = 0u64;
    let mut cancelled = false;
    loop {
        let n = match stdout.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(dest);
                return Err(format!("读取下载数据失败：{e}"));
            }
        };
        if n == 0 {
            break;
        }
        if let Err(e) = file.write_all(&buf[..n]) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(dest);
            return Err(format!("写入下载文件失败：{e}"));
        }
        done += n as u64;
        if done > MAX_ARCHIVE_BYTES {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(dest);
            return Err("更新包体积超过上限".into());
        }
        if !progress(done, 0) {
            cancelled = true;
            let _ = child.kill();
            break;
        }
    }
    drop(file);
    if cancelled {
        let _ = child.wait();
        let _ = std::fs::remove_file(dest);
        return Err(CANCELLED.into());
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("等待 curl 退出失败：{e}"))?;
    if !output.status.success() {
        let _ = std::fs::remove_file(dest);
        return Err(format!(
            "curl 下载失败：{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}
