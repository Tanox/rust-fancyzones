//! 应用内更新的共享类型、常量与更新源地址解析。

use super::feed::{Asset, Release};
use super::version::Version;

/// 默认更新源：本仓库 GitHub Release 列表（按版本择优，避免 `latest` 停在旧 tag）。
pub const DEFAULT_FEED_URL: &str =
    "https://api.github.com/repos/sutchan/rust-fancyzones/releases?per_page=100";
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
    UpToDate {
        current: Version,
        /// 远端最高稳定版（排障用：可看出是否远端尚未发布新版本）。
        remote: Option<Version>,
    },
    Available(Box<UpdateInfo>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Download = 1,
    Verify = 2,
    Extract = 3,
}

/// 当前更新源地址：默认 GitHub API；仅调试构建允许 `RUST_FANCYZONES_UPDATE_URL` 镜像覆盖，
/// 发布构建忽略环境变量，锁定官方更新源以防镜像投毒。
pub fn feed_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("RUST_FANCYZONES_UPDATE_URL") {
        let trimmed = url.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    DEFAULT_FEED_URL.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_url_is_locked_in_release_and_overridable_in_debug() {
        std::env::set_var("RUST_FANCYZONES_UPDATE_URL", "https://mirror.invalid/feed");
        let url = feed_url();
        std::env::remove_var("RUST_FANCYZONES_UPDATE_URL");
        assert_eq!(
            url,
            if cfg!(debug_assertions) {
                "https://mirror.invalid/feed"
            } else {
                DEFAULT_FEED_URL
            }
        );
    }
}
