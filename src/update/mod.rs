//! 应用内更新：版本号解析比较、发布信息解析、下载校验与安装。
//!
//! 共享核心（版本/发布 JSON/资产选择/SHA256/下载与解压编排）全平台编译；
//! 网络走 `http`（Windows WinHTTP；macOS/Linux curl），安装走 `install_win` /
//! `install_unix`。Windows 更新包固定为完整独立版 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`。

pub mod cli;
mod feed;
mod http;
#[cfg(not(windows))]
pub(crate) mod install_unix;
#[cfg(windows)]
pub(crate) mod install_win;
mod sha256;
mod version;

pub use feed::{Asset, Release};
pub use version::Version;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// 默认更新源：本仓库最新 GitHub Release。
pub const DEFAULT_FEED_URL: &str =
    "https://api.github.com/repos/Tanox/rust-fancyzones/releases/latest";
/// 取消标记（下载进度回调返回 false 时返回该错误）。
pub const CANCELLED: &str = "已取消";
/// 更新包与解压产物体积上限（防止畸形/恶意发布耗尽磁盘与内存）。
pub(crate) const MAX_ARCHIVE_BYTES: u64 = 1_500_000_000;
/// 解压目录合计允许的最大字节数。
const MAX_EXTRACTED_BYTES: u64 = 1_500_000_000;
/// 更新包允许的最大条目数。
const MAX_ARCHIVE_ENTRIES: usize = 20_000;

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub release: Release,
    pub asset: Asset,
    pub checksum_asset: Option<Asset>,
}

pub enum CheckResult {
    UpToDate { current: Version },
    Available(Box<UpdateInfo>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Download = 1,
    Verify = 2,
    Extract = 3,
}

/// 当前更新源地址：默认 GitHub API，可用 `FANCYZONES_UPDATE_URL` 覆盖（镜像/测试）。
pub fn feed_url() -> String {
    std::env::var("FANCYZONES_UPDATE_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_FEED_URL.to_string())
}

/// 检查最新 Release 是否有比当前版本更新的发布包。
pub fn check() -> Result<CheckResult, String> {
    let current = Version::current();
    let body = http::get_text(&feed_url())?;
    let release = feed::parse_release(&body)?;
    if release.version <= current {
        return Ok(CheckResult::UpToDate { current });
    }
    let asset = feed::select_asset(&release)?.clone();
    let checksum_asset = feed::checksum_asset(&release).cloned();
    Ok(CheckResult::Available(Box::new(UpdateInfo {
        release,
        asset,
        checksum_asset,
    })))
}

/// 下载、校验并解压更新包到 `workdir\extracted`，返回解压目录。
/// `progress` 返回 false 表示用户取消，返回 `CANCELLED` 错误。
pub fn prepare(
    info: &UpdateInfo,
    workdir: &Path,
    progress: &mut dyn FnMut(Stage, u64, u64) -> bool,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(workdir).map_err(|e| format!("无法创建临时目录：{e}"))?;
    if !progress(Stage::Download, 0, info.asset.size) {
        return Err(CANCELLED.into());
    }
    let archive = workdir.join(&info.asset.name);
    http::download(&info.asset.url, &archive, &mut |done, total| {
        progress(
            Stage::Download,
            done,
            if total > 0 { total } else { info.asset.size },
        )
    })?;
    let downloaded = std::fs::metadata(&archive)
        .map(|m| m.len())
        .map_err(|e| format!("读取已下载文件信息失败：{e}"))?;
    if info.asset.size > 0 && downloaded != info.asset.size {
        let _ = std::fs::remove_file(&archive);
        return Err(format!(
            "下载文件大小不符：期望 {} 字节，实际 {downloaded} 字节",
            info.asset.size
        ));
    }
    if downloaded > MAX_ARCHIVE_BYTES {
        let _ = std::fs::remove_file(&archive);
        return Err("更新包体积超过上限，已中止".into());
    }

    if !progress(Stage::Verify, 0, 0) {
        return Err(CANCELLED.into());
    }
    let sums = match &info.checksum_asset {
        Some(asset) => {
            let text = http::get_text(&asset.url).map_err(|e| format!("下载校验文件失败：{e}"))?;
            feed::parse_checksums(&text)
        }
        None => HashMap::new(),
    };
    let Some(expected) = feed::expected_digest(&info.asset, &sums) else {
        let _ = std::fs::remove_file(&archive);
        return Err("更新源未提供 SHA256 校验值，已中止更新".into());
    };
    let actual = sha256::file_hex(&archive).map_err(|e| format!("计算 SHA256 失败：{e}"))?;
    if !actual.eq_ignore_ascii_case(expected.trim()) {
        let _ = std::fs::remove_file(&archive);
        return Err(format!("SHA256 校验失败：期望 {expected}，实际 {actual}"));
    }

    if !progress(Stage::Extract, 0, 0) {
        return Err(CANCELLED.into());
    }
    let extracted = workdir.join("extracted");
    if extracted.exists() {
        let _ = std::fs::remove_dir_all(&extracted);
    }
    std::fs::create_dir_all(&extracted).map_err(|e| format!("无法创建解压目录：{e}"))?;
    let checked = extract_archive(&archive, &extracted).and_then(|_| validate_payload(&extracted));
    let _ = std::fs::remove_file(&archive);
    if let Err(err) = checked {
        let _ = std::fs::remove_dir_all(&extracted);
        return Err(err);
    }
    Ok(extracted)
}

fn tar_command() -> std::process::Command {
    #[cfg(windows)]
    {
        if let Ok(root) = std::env::var("SystemRoot") {
            let tar = Path::new(&root).join("System32").join("tar.exe");
            if tar.is_file() {
                return std::process::Command::new(tar);
            }
        }
        std::process::Command::new("tar")
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("tar")
    }
}

fn safe_entry(entry: &str) -> bool {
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
fn validate_listing(stdout: &[u8]) -> Result<(), String> {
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
fn validate_types(stdout: &[u8]) -> Result<(), String> {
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
fn validate_extracted(root: &Path) -> Result<(), String> {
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
                let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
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

/// 解压 zip / tar.gz（Windows 10+ 自带 bsdtar；macOS/Linux 自带 tar）。
fn extract_archive(archive: &Path, dest: &Path) -> Result<(), String> {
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

fn validate_payload(extracted: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let required = ["FancyZonesTray.exe", "FancyZonesCore.exe"];
    #[cfg(not(windows))]
    let required = ["fancyzones-tray"];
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

/// 每次更新的独立工作目录（位于系统临时目录，带时间戳避免可预测路径冲突）。
pub fn new_workdir() -> PathBuf {
    let root = std::env::temp_dir().join("FancyZonesTrayUpdate");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = root.join(format!("work-{}-{stamp}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// 启动后延迟清理旧的更新临时目录（等更新助手进程退出并释放自身文件）。
/// 目前仅 Windows 托盘启动时调用，非 Windows 平台保留共享实现避免死代码告警。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn cleanup_temp_later() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(4));
        let root = std::env::temp_dir().join("FancyZonesTrayUpdate");
        let own_prefix = format!("work-{}-", std::process::id());
        let Ok(entries) = std::fs::read_dir(&root) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("work-") && !name.starts_with(&own_prefix) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_archive_entries() {
        assert!(safe_entry("FancyZonesTray.exe"));
        assert!(safe_entry("zh-CN/ModernWpf.dll"));
        assert!(safe_entry("zh-CN\\ModernWpf.dll"));
        assert!(!safe_entry("../evil.exe"));
        assert!(!safe_entry("a/../../evil.exe"));
        assert!(!safe_entry("/etc/passwd"));
        assert!(!safe_entry("\\windows\\system32\\evil.dll"));
        assert!(!safe_entry("C:/evil.exe"));
        assert!(!safe_entry(""));
    }

    #[test]
    fn validates_listing_and_types() {
        assert!(validate_listing(b"FancyZonesTray.exe\nzh-CN/ModernWpf.dll\n").is_ok());
        assert!(validate_listing(b"../evil.exe\n").is_err());
        assert!(validate_listing(b"").is_err());
        let too_many = (0..=MAX_ARCHIVE_ENTRIES)
            .map(|i| format!("f{i}.txt"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(validate_listing(too_many.as_bytes()).is_err());
        assert!(validate_types(b"-rw-r--r--  0 u g 1 Jan 1 00:00 a.exe").is_ok());
        assert!(validate_types(b"drwxr-xr-x  0 u g 0 Jan 1 00:00 dir").is_ok());
        assert!(validate_types(b"lrwxrwxrwx  0 u g 7 Jan 1 00:00 link -> target").is_err());
        assert!(validate_types(b"hrw-r--r--  0 u g 1 Jan 1 00:00 hard").is_err());
    }

    #[test]
    fn rejects_symlink_in_extracted_tree() {
        let dir = std::env::temp_dir().join(format!(
            "fz-extract-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub").join("ok.txt"), b"hello").unwrap();
        assert!(validate_extracted(&dir).is_ok());
        #[cfg(windows)]
        let link_result = std::os::windows::fs::symlink_file(
            dir.join("sub").join("ok.txt"),
            dir.join("link.txt"),
        );
        #[cfg(unix)]
        let link_result =
            std::os::unix::fs::symlink(dir.join("sub").join("ok.txt"), dir.join("link.txt"));
        if link_result.is_ok() {
            assert!(validate_extracted(&dir).is_err());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
