//! 应用内更新：版本号解析比较、发布信息解析、下载校验与安装。
//!
//! 共享核心（版本/发布 JSON/资产选择/SHA256/下载与解压编排）全平台编译；
//! 网络走 `http`（Windows WinHTTP；macOS/Linux curl），安装走 `install_win` /
//! `install_unix`。Windows 更新包固定为完整独立版 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`。

#[cfg(windows)]
#[path = "apply_result.rs"]
pub(crate) mod apply_result;
#[path = "archive.rs"]
mod archive;
#[path = "archive_layout.rs"]
mod archive_layout;
pub mod cli;
use archive::extract_archive;
// base64 解码与内嵌公钥供全平台验签共用（Windows CryptoAPI / 其它平台纯 Rust）。
#[path = "base64.rs"]
mod base64;
mod feed;
mod http;
#[cfg(not(windows))]
pub(crate) mod install_unix;
#[cfg(windows)]
pub(crate) mod install_win;
#[path = "policy.rs"]
mod policy;
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
#[path = "rsa_math.rs"]
mod rsa_math;
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
#[path = "rsa_verify.rs"]
mod rsa_verify;
mod sha256;
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
#[path = "sha256_pure.rs"]
mod sha256_pure;
#[path = "signature.rs"]
mod signature;
#[path = "signature_key.rs"]
mod signature_key;
#[path = "types.rs"]
mod types;
mod version;

pub(crate) use types::MAX_ARCHIVE_BYTES;
pub use types::{feed_url, CheckResult, Stage, UpdateInfo, CANCELLED};
pub use version::Version;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// 检查最新 Release 是否有比当前版本更新的发布包。
pub fn check() -> Result<CheckResult, String> {
    let current = Version::current();
    let body = http::get_text(&feed_url())?;
    let releases = feed::parse_releases(&body)?;
    let remote = feed::newest_stable(&releases).map(|r| r.version.clone());
    let Some(release) = feed::select_newest(&releases, &current) else {
        return Ok(CheckResult::UpToDate { current, remote });
    };
    let asset = feed::select_asset(release)?.clone();
    let checksum_asset = feed::checksum_asset(release).cloned();
    let signature_asset = feed::signature_asset(release).cloned();
    Ok(CheckResult::Available(Box::new(UpdateInfo {
        release: release.clone(),
        asset,
        checksum_asset,
        signature_asset,
    })))
}

/// 下载、校验并解压更新包到 `workdir\extracted`，返回解压目录。
/// `progress` 返回 false 表示用户取消，返回 `CANCELLED` 错误。
pub fn prepare(
    info: &UpdateInfo,
    workdir: &Path,
    progress: &mut dyn FnMut(Stage, u64, u64) -> bool,
) -> Result<PathBuf, String> {
    workdir::ensure_workdir(workdir).map_err(|e| format!("无法创建临时目录：{e}"))?;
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

    // 校验与解压期间持有归档句柄（Windows 阻止替换），解压后复核哈希；离开作用域自动释放
    let result = {
        let _lock = archive::lock_archive(&archive)?;
        verify_and_extract(info, &archive, workdir, progress)
    };
    let _ = std::fs::remove_file(&archive);
    result
}

/// 校验 SHA256、解压并在解压后复核归档哈希；调用方负责持有归档锁与清理文件。
fn verify_and_extract(
    info: &UpdateInfo,
    archive: &Path,
    workdir: &Path,
    progress: &mut dyn FnMut(Stage, u64, u64) -> bool,
) -> Result<PathBuf, String> {
    if !progress(Stage::Verify, 0, 0) {
        return Err(CANCELLED.into());
    }
    let sums = match &info.checksum_asset {
        Some(asset) => {
            let text = http::get_text(&asset.url).map_err(|e| format!("下载校验文件失败：{e}"))?;
            // 全平台先验签 SHA256SUMS.txt，再用其中的哈希校验更新包；禁止回退到未签名的 asset.digest。
            if !signature::verification_disabled() {
                let sig = info.signature_asset.as_ref().ok_or_else(|| {
                    format!("更新源缺少签名文件 {}", signature::SIGNATURE_ASSET_NAME)
                })?;
                let sig_text =
                    http::get_text(&sig.url).map_err(|e| format!("下载校验文件签名失败：{e}"))?;
                signature::verify_signature(text.as_bytes(), &sig_text)
                    .map_err(|e| format!("校验文件验签失败：{e}"))?;
            }
            feed::parse_checksums(&text)
        }
        None => {
            if !signature::verification_disabled() {
                return Err("更新源缺少 SHA256SUMS.txt，无法验签，已中止更新".into());
            }
            HashMap::new()
        }
    };
    // 仅调试演练允许回退到 asset.digest；生产构建（含非 Windows）只接受已验签清单摘要。
    let allow_digest_fallback = signature::verification_disabled();
    let Some(expected) = feed::expected_digest(&info.asset, &sums, allow_digest_fallback) else {
        return Err("更新源未提供已验签的 SHA256 校验值，已中止更新".into());
    };
    let actual = sha256::file_hex(archive).map_err(|e| format!("计算 SHA256 失败：{e}"))?;
    if !actual.eq_ignore_ascii_case(expected.trim()) {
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
    let checked = extract_archive(archive, &extracted)
        .and_then(|_| archive::verify_unchanged(archive, &actual))
        .and_then(|_| archive_layout::normalize_payload_layout(&extracted));
    if let Err(err) = checked {
        let _ = std::fs::remove_dir_all(&extracted);
        return Err(err);
    }
    Ok(extracted)
}

#[path = "workdir.rs"]
mod workdir;
pub use workdir::new_workdir;
// 仅 Windows 托盘启动时调用；非 Windows 不导出，避免 unused import 告警（Linux CI clippy -D warnings）
#[cfg(windows)]
pub use workdir::cleanup_temp_later;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
