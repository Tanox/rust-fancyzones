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

pub fn parse_release(json: &str) -> Result<Release, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("解析发布信息失败：{e}"))?;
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
        "windows" => format!("FancyZonesTray-v{version}-windows-{arch}-standalone.zip"),
        "macos" => format!("FancyZonesTray-v{version}-macos-{arch}.zip"),
        _ => format!("FancyZonesTray-v{version}-linux-{arch}.tar.gz"),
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

/// 期望校验值：优先 SHA256SUMS.txt 条目，其次 GitHub asset digest。
pub fn expected_digest(asset: &Asset, sums: &HashMap<String, String>) -> Option<String> {
    if let Some(hash) = sums.get(&asset.name) {
        return Some(hash.clone());
    }
    asset
        .digest
        .as_ref()
        .map(|digest| digest.strip_prefix("sha256:").unwrap_or(digest).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_expected_asset_names_per_platform() {
        let v = Version::parse("2.0.24").unwrap();
        assert_eq!(
            expected_asset_name_for("windows", "x64", &v),
            "FancyZonesTray-v2.0.24-windows-x64-standalone.zip"
        );
        assert_eq!(
            expected_asset_name_for("macos", "arm64", &v),
            "FancyZonesTray-v2.0.24-macos-arm64.zip"
        );
        assert_eq!(
            expected_asset_name_for("linux", "x64", &v),
            "FancyZonesTray-v2.0.24-linux-x64.tar.gz"
        );
    }

    #[test]
    fn parses_release_and_selects_asset() {
        let json = r#"{
            "tag_name": "v9.9.9",
            "html_url": "https://example.invalid/release",
            "body": "notes",
            "assets": [
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.invalid/sums", "size": 10},
                {"name": "FancyZonesTray-v9.9.9-windows-x64-standalone.zip", "browser_download_url": "https://example.invalid/pkg.zip", "size": 123, "digest": "sha256:abc"},
                {"name": "FancyZonesTray-v9.9.9-windows-arm64-standalone.zip", "browser_download_url": "https://example.invalid/pkg-arm.zip", "size": 123, "digest": "sha256:def"},
                {"name": "FancyZonesTray-v9.9.9-macos-arm64.zip", "browser_download_url": "https://example.invalid/mac-arm64.zip", "size": 1},
                {"name": "FancyZonesTray-v9.9.9-macos-x64.zip", "browser_download_url": "https://example.invalid/mac-x64.zip", "size": 1},
                {"name": "FancyZonesTray-v9.9.9-linux-arm64.tar.gz", "browser_download_url": "https://example.invalid/linux-arm64.tar.gz", "size": 1},
                {"name": "FancyZonesTray-v9.9.9-linux-x64.tar.gz", "browser_download_url": "https://example.invalid/linux-x64.tar.gz", "size": 1},
                {"name": "../evil.zip", "browser_download_url": "https://example.invalid/evil", "size": 1}
            ]
        }"#;
        let release = parse_release(json).unwrap();
        assert_eq!(release.version.to_string(), "9.9.9");
        assert_eq!(release.assets.len(), 7);
        let asset = select_asset(&release).unwrap();
        // 断言按当前平台选择对应资产（Windows 为完整独立版，macOS/Linux 为平台归档）。
        assert_eq!(asset.name, expected_asset_name(&release.version));
        assert!(checksum_asset(&release).is_some());
    }

    #[test]
    fn surfaces_server_error_message() {
        let err = parse_release(r#"{"message":"API rate limit exceeded"}"#).unwrap_err();
        assert!(err.contains("API rate limit exceeded"));
    }

    #[test]
    fn parses_checksums_and_prefers_sums_over_digest() {
        let hash = "a".repeat(64);
        let text = format!(
            "{hash}  FancyZonesTray-v2.0.24-windows-x64-standalone.zip\nnot-a-hash  x\n"
        );
        let sums = parse_checksums(&text);
        let asset = Asset {
            name: "FancyZonesTray-v2.0.24-windows-x64-standalone.zip".into(),
            url: "https://example.invalid/a".into(),
            size: 1,
            digest: Some("sha256:bbbb".into()),
        };
        assert_eq!(
            expected_digest(&asset, &sums).as_deref(),
            Some(hash.as_str())
        );
        let empty = HashMap::new();
        assert_eq!(expected_digest(&asset, &empty).as_deref(), Some("bbbb"));
    }
}
