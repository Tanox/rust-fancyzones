//! 应用内更新：版本号解析比较、发布信息解析、下载校验与安装。
//!
//! 共享核心（版本/发布 JSON/资产选择/SHA256/下载与解压编排）全平台编译；
//! 网络走 `http`（Windows WinHTTP；macOS/Linux curl），安装走 `install_win` /
//! `install_unix`。Windows 更新包固定为完整独立版 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`。

#[path = "archive.rs"]
mod archive;
pub mod cli;
use archive::extract_archive;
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
#[path = "tests.rs"]
mod tests;
