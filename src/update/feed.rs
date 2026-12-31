//! GitHub Release JSON 解析、平台资产选择与 SHA256SUMS.txt 解析。

use std::collections::HashMap;

use serde_json::Value;

use super::version::Version;

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub digest: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Release {
    pub version: Version,
    pub tag: String,
    pub html_url: String,
    pub assets: Vec<Asset>,
}

#[path = "feed_releases.rs"]
mod releases;
pub use releases::{newest_stable, parse_releases, select_newest};

/// 解析单个 Release 对象（单条入口与单测使用；`/releases` 列表走 `parse_releases`）。
#[cfg_attr(not(test), allow(dead_code))]
pub fn parse_release(json: &str) -> Result<Release, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("解析发布信息失败：{e}"))?;
    parse_release_value(&value)
}

/// 从已解析的 JSON 对象构造发布信息，供单条与 `/releases` 数组共用。
pub(super) fn parse_release_value(value: &Value) -> Result<Release, String> {
    if let Some(msg) = value.get("message").and_then(|v| v.as_str()) {
        return Err(format!("更新服务器返回错误：{msg}"));
    }
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "发布信息缺少 tag_name".to_string())?;
    let version = Version::parse(tag).ok_or_else(|| format!("无法解析发布版本号：{tag}"))?;
    let html_url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let assets = value
        .get("assets")
        .and_then(|v| v.as_array())
        .map(|items| items.iter().filter_map(parse_asset).collect())
        .unwrap_or_default();
    Ok(Release {
        version,
        tag: tag.to_string(),
        html_url,
        assets,
    })
}

fn parse_asset(value: &Value) -> Option<Asset> {
    let name = value.get("name")?.as_str()?.trim().to_string();
    if name.is_empty() || name.contains(['/', '\\']) || name.contains("..") {
        return None;
    }
    let url = value
        .get("browser_download_url")?
        .as_str()?
        .trim()
        .to_string();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let size = value.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
    let digest = value
        .get("digest")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    Some(Asset {
        name,
        url,
        size,
        digest,
    })
}

/// 当前平台/架构对应的更新包名（Windows 固定完整独立版）。
pub fn expected_asset_name_for(platform: &str, arch: &str, version: &Version) -> String {
    match platform {
        "windows" => format!("rust-fancyzones-v{version}-windows-{arch}-standalone.zip"),
        "macos" => format!("rust-fancyzones-v{version}-macos-{arch}.zip"),
        _ => format!("rust-fancyzones-v{version}-linux-{arch}.tar.gz"),
    }
}

pub fn expected_asset_name(version: &Version) -> String {
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    #[cfg(windows)]
    let platform = "windows";
    #[cfg(target_os = "macos")]
    let platform = "macos";
    #[cfg(target_os = "linux")]
    let platform = "linux";
    expected_asset_name_for(platform, arch, version)
}

pub fn select_asset(release: &Release) -> Result<&Asset, String> {
    let want = expected_asset_name(&release.version);
    release
        .assets
        .iter()
        .find(|a| a.name == want)
        .ok_or_else(|| format!("发布 {} 缺少适用于当前平台的更新包：{want}", release.tag))
}

pub fn checksum_asset(release: &Release) -> Option<&Asset> {
    release.assets.iter().find(|a| a.name == "SHA256SUMS.txt")
}

pub fn signature_asset(release: &Release) -> Option<&Asset> {
    release
        .assets
        .iter()
        .find(|a| a.name == super::signature::SIGNATURE_ASSET_NAME)
}

/// 解析 `sha256sum` 输出（`<hex>  <文件名>` 或 `<hex> *<文件名>`）。
pub fn parse_checksums(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(name)) = (parts.next(), parts.next()) else {
            continue;
        };
        if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            map.insert(name.trim_start_matches('*').to_string(), hash.to_string());
        }
    }
    map
}

/// 期望校验值：只接受已验签的 `SHA256SUMS.txt` 条目；仅在允许非签名回退的构建中
/// 才使用 GitHub asset digest。
pub fn expected_digest(
    asset: &Asset,
    sums: &HashMap<String, String>,
    allow_digest_fallback: bool,
) -> Option<String> {
    if let Some(hash) = sums.get(&asset.name) {
        return Some(hash.clone());
    }
    if allow_digest_fallback {
        return asset
            .digest
            .as_ref()
            .map(|digest| digest.strip_prefix("sha256:").unwrap_or(digest).to_string());
    }
    None
}

#[cfg(test)]
#[path = "feed_tests.rs"]
mod tests;
