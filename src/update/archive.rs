//! 更新包解压与安全校验：路径、条目类型、条目数与总体积限制。

use std::fs::File;
use std::path::Path;

/// 解压目录合计允许的最大字节数。
pub(super) const MAX_EXTRACTED_BYTES: u64 = 1_500_000_000;
/// 更新包允许的最大条目数。
pub(super) const MAX_ARCHIVE_ENTRIES: usize = 20_000;

fn tar_command() -> std::process::Command {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
        // 只信任系统目录自带的 bsdtar；SystemRoot 可被进程伪造，故改用 GetSystemDirectoryW。
        let mut buf = [0u16; 260];
        // SAFETY: `buf` 是本帧栈数组，容量即传入长度；失败返回 0 或超长由下面统一处理。
        let len = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
        if len == 0 || len >= buf.len() {
            return std::process::Command::new("");
        }
        let dir = String::from_utf16_lossy(&buf[..len]);
        std::process::Command::new(Path::new(&dir).join("tar.exe"))
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("tar")
    }
}

pub(super) fn safe_entry(entry: &str) -> bool {
    if entry.is_empty() || entry.starts_with('/') || entry.starts_with('\\') {
        return false;
    }
    let normalized = entry.replace('\\', "/");
    if normalized.contains(':') {
        return false;
    }
    !normalized.split('/').any(|part| part == "..")
}

/// 校验 `tar -tf` 列出的条目路径：拒绝绝对路径、盘符与 `..`，并限制条目数量。
pub(super) fn validate_listing(stdout: &[u8]) -> Result<(), String> {
    let names = String::from_utf8_lossy(stdout);
    let mut count = 0usize;
    for line in names.lines().map(str::trim).filter(|l| !l.is_empty()) {
        count += 1;
        if count > MAX_ARCHIVE_ENTRIES {
            return Err(format!("更新包条目数超过上限（{MAX_ARCHIVE_ENTRIES}）"));
        }
        if !safe_entry(line) {
            return Err(format!("更新包包含不安全的路径：{line}"));
        }
    }
    if count == 0 {
        return Err("更新包为空或格式不受支持".into());
    }
    Ok(())
}

/// 校验 `tar -tvf` 的条目类型：只允许普通文件与目录，拒绝符号链接/硬链接/设备等。
pub(super) fn validate_types(stdout: &[u8]) -> Result<(), String> {
    let text = String::from_utf8_lossy(stdout);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let first = line.as_bytes().first().copied().unwrap_or(0) as char;
        if !matches!(first, '-' | 'd') {
            return Err(format!("更新包包含不支持的条目类型：{}", line.trim()));
        }
    }
    Ok(())
}

/// 解压后遍历实际落盘目录：拒绝符号链接/特殊文件并限制条目数与总字节数。
pub(super) fn validate_extracted(root: &Path) -> Result<(), String> {
    let mut stack = vec![root.to_path_buf()];
    let mut count = 0usize;
    let mut total = 0u64;
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("遍历解压目录失败：{e}"))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("遍历解压目录条目失败：{e}"))?;
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|e| format!("读取解压条目类型失败：{e}"))?;
            if kind.is_symlink() {
                return Err(format!("更新包包含符号链接：{}", path.display()));
            }
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() {
                count += 1;
                if count > MAX_ARCHIVE_ENTRIES {
                    return Err(format!("解压条目数超过上限（{MAX_ARCHIVE_ENTRIES}）"));
                }
                let len = entry
                    .metadata()
                    .map_err(|e| format!("读取解压条目大小失败：{e}"))?
                    .len();
                total = total.saturating_add(len);
                if total > MAX_EXTRACTED_BYTES {
                    return Err("解压后体积超过上限".into());
                }
            } else {
                return Err(format!("更新包包含不支持的条目：{}", path.display()));
            }
        }
    }
    Ok(())
}

/// 校验解压产物是否包含运行所需文件（Windows 为单一可执行文件 `rust-fancyzones.exe`）。
pub(super) fn validate_payload(extracted: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let required = ["rust-fancyzones.exe"];
    #[cfg(not(windows))]
    let required = ["rust-fancyzones"];
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|name| !extracted.join(name).is_file())
        .collect();
    if !missing.is_empty() {
        return Err(format!("更新包缺少必要文件：{}", missing.join(", ")));
    }
    Ok(())
}

/// 校验与解压期间持有归档的只读句柄：Windows 用 `FILE_SHARE_READ` 阻止其它进程改写或替换
/// 已校验的更新包（关闭校验与解压之间的 TOCTOU 窗口）；Unix 由 `verify_unchanged` 复核兜底。
pub(super) fn lock_archive(archive: &Path) -> Result<File, String> {
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.share_mode(0x0000_0001);
    }
    opts.open(archive)
        .map_err(|e| format!("无法锁定更新包：{e}"))
}

/// 解压后复核归档哈希：与校验阶段一致才算完成，否则视为归档被替换并中止。
pub(super) fn verify_unchanged(archive: &Path, expected_hex: &str) -> Result<(), String> {
    let again = super::sha256::file_hex(archive).map_err(|e| format!("复核更新包哈希失败：{e}"))?;
    if again.eq_ignore_ascii_case(expected_hex.trim()) {
        Ok(())
    } else {
        Err("更新包在校验后被修改，已中止更新".into())
    }
}

/// 解压 zip / tar.gz（Windows 10+ 自带 bsdtar；macOS/Linux 自带 tar）。
pub(super) fn extract_archive(archive: &Path, dest: &Path) -> Result<(), String> {
    let listing = tar_command()
        .arg("-tf")
        .arg(archive)
        .output()
        .map_err(|e| format!("无法运行 tar 读取更新包：{e}"))?;
    if !listing.status.success() {
        return Err(format!(
            "无法读取更新包（tar 退出码 {:?}）：{}",
            listing.status.code(),
            String::from_utf8_lossy(&listing.stderr).trim()
        ));
    }
    validate_listing(&listing.stdout)?;
    let verbose = tar_command()
        .arg("-tvf")
        .arg(archive)
        .output()
        .map_err(|e| format!("无法运行 tar 检查更新包条目：{e}"))?;
    if !verbose.status.success() {
        return Err(format!(
            "无法检查更新包条目（tar 退出码 {:?}）",
            verbose.status.code()
        ));
    }
    validate_types(&verbose.stdout)?;
    let output = tar_command()
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(dest)
        .output()
        .map_err(|e| format!("无法运行 tar 解压更新包：{e}"))?;
    if !output.status.success() {
        return Err(format!(
            "解压更新包失败：{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    validate_extracted(dest)
}
