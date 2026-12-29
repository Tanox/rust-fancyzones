//! 应用内更新的共享类型、常量与更新源地址解析。

use super::feed::{Asset, Release};
use super::version::Version;

/// 默认更新源：本仓库最新 GitHub Release。
pub const DEFAULT_FEED_URL: &str =
    "https://api.github.com/repos/sutchan/rust-fancyzones/releases/latest";
/// 取消标记（下载进度回调返回 false 时返回该错误）。
pub const CANCELLED: &str = "已取消";
/// 更新包与解压产物体积上限（防止畸形/恶意发布耗尽磁盘与内存）。
pub(crate) const MAX_ARCHIVE_BYTES: u64 = 1_500_000_000;

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub release: Release,
    pub asset: Asset,
    pub checksum_asset: Option<Asset>,
    pub signature_asset: Option<Asset>,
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

/// 当前更新源地址：默认 GitHub API，可用 `RUST_FANCYZONES_UPDATE_URL` 覆盖（镜像/测试）。
pub fn feed_url() -> String {
    std::env::var("RUST_FANCYZONES_UPDATE_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_FEED_URL.to_string())
}
