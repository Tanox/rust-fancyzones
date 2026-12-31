use super::*;

#[test]
fn builds_expected_asset_names_per_platform() {
    let v = Version::parse("2.0.24").unwrap();
    assert_eq!(
        expected_asset_name_for("windows", "x64", &v),
        "rust-fancyzones-v2.0.24-windows-x64-standalone.zip"
    );
    assert_eq!(
        expected_asset_name_for("macos", "arm64", &v),
        "rust-fancyzones-v2.0.24-macos-arm64.zip"
    );
    assert_eq!(
        expected_asset_name_for("linux", "x64", &v),
        "rust-fancyzones-v2.0.24-linux-x64.tar.gz"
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
                {"name": "rust-fancyzones-v9.9.9-windows-x64-standalone.zip", "browser_download_url": "https://example.invalid/pkg.zip", "size": 123, "digest": "sha256:abc"},
                {"name": "rust-fancyzones-v9.9.9-windows-arm64-standalone.zip", "browser_download_url": "https://example.invalid/pkg-arm.zip", "size": 123, "digest": "sha256:def"},
                {"name": "rust-fancyzones-v9.9.9-macos-arm64.zip", "browser_download_url": "https://example.invalid/mac-arm64.zip", "size": 1},
                {"name": "rust-fancyzones-v9.9.9-macos-x64.zip", "browser_download_url": "https://example.invalid/mac-x64.zip", "size": 1},
                {"name": "rust-fancyzones-v9.9.9-linux-arm64.tar.gz", "browser_download_url": "https://example.invalid/linux-arm64.tar.gz", "size": 1},
                {"name": "rust-fancyzones-v9.9.9-linux-x64.tar.gz", "browser_download_url": "https://example.invalid/linux-x64.tar.gz", "size": 1},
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
    let text =
        format!("{hash}  rust-fancyzones-v2.0.24-windows-x64-standalone.zip\nnot-a-hash  x\n");
    let sums = parse_checksums(&text);
    let asset = Asset {
        name: "rust-fancyzones-v2.0.24-windows-x64-standalone.zip".into(),
        url: "https://example.invalid/a".into(),
        size: 1,
        digest: Some("sha256:bbbb".into()),
    };
    assert_eq!(
        expected_digest(&asset, &sums, true).as_deref(),
        Some(hash.as_str())
    );
    assert_eq!(
        expected_digest(&asset, &sums, false).as_deref(),
        Some(hash.as_str())
    );
    let empty = HashMap::new();
    assert_eq!(
        expected_digest(&asset, &empty, true).as_deref(),
        Some("bbbb")
    );
    // 已验签清单缺目标资产时必须拒绝，不能回退到未签名 digest
    assert_eq!(expected_digest(&asset, &empty, false), None);
}

fn rel(tag: &str, platform_asset: bool, draft: bool, prerelease: bool) -> serde_json::Value {
    let version = Version::parse(tag).unwrap();
    let mut names = vec![
        "SHA256SUMS.txt".to_string(),
        "SHA256SUMS.txt.sig".to_string(),
    ];
    if platform_asset {
        names.push(expected_asset_name(&version));
    }
    let assets: Vec<serde_json::Value> = names
        .iter()
        .map(|name| {
            serde_json::json!({
                "name": name,
                "browser_download_url": format!("https://example.invalid/{name}"),
                "size": 100,
            })
        })
        .collect();
    serde_json::json!({
        "tag_name": tag,
        "html_url": format!("https://example.invalid/releases/tag/{tag}"),
        "draft": draft,
        "prerelease": prerelease,
        "assets": assets,
    })
}

#[test]
fn parses_releases_array_and_skips_draft_prerelease_and_bad_tags() {
    let list = serde_json::json!([
        rel("v2.0.80", true, false, false),
        rel("v9.9.9", true, true, false),
        rel("v9.9.8", true, false, true),
        serde_json::json!({"tag_name": "not-a-version"}),
        serde_json::json!({"foo": "bar"}),
    ]);
    let releases = parse_releases(&list.to_string()).unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].version.to_string(), "2.0.80");
    assert!(select_asset(&releases[0]).is_ok());
}

#[test]
fn parse_releases_surfaces_server_error_and_empty_list() {
    let err = parse_releases(r#"{"message":"API rate limit exceeded"}"#).unwrap_err();
    assert!(err.contains("更新服务器返回错误：API rate limit exceeded"));
    let err = parse_releases("[]").unwrap_err();
    assert!(err.contains("未返回可用的稳定版本"));
    let err = parse_releases(r#"{"tag_name":"v2.0.80"}"#).unwrap_err();
    assert!(err.contains("不是数组"));
}

#[test]
fn select_newest_picks_highest_stable_above_current() {
    let list = serde_json::json!([
        rel("v2.0.79", true, false, false),
        rel("v2.0.90", true, false, false),
        rel("v2.0.85", true, false, false),
        rel("v2.0.99", true, false, true),
    ]);
    let releases = parse_releases(&list.to_string()).unwrap();
    let picked = select_newest(&releases, &Version::parse("2.0.80").unwrap()).unwrap();
    assert_eq!(picked.version.to_string(), "2.0.90");
    assert!(select_newest(&releases, &Version::parse("2.0.90").unwrap()).is_none());
}

#[test]
fn select_newest_prefers_release_with_current_platform_asset_on_tie() {
    let list = serde_json::json!([
        rel("v2.0.90", false, false, false),
        rel("v2.0.90", true, false, false),
    ]);
    let releases = parse_releases(&list.to_string()).unwrap();
    let picked = select_newest(&releases, &Version::parse("2.0.80").unwrap()).unwrap();
    assert_eq!(
        select_asset(picked).unwrap().name,
        expected_asset_name(&picked.version)
    );
}

#[test]
fn newest_stable_exposes_remote_version_for_diagnostics() {
    let list = serde_json::json!([
        rel("v2.0.80", true, false, false),
        rel("v2.0.79", true, false, false),
    ]);
    let releases = parse_releases(&list.to_string()).unwrap();
    assert_eq!(
        newest_stable(&releases).unwrap().version.to_string(),
        "2.0.80"
    );
    assert!(select_newest(&releases, &Version::parse("2.0.122").unwrap()).is_none());
}

#[test]
fn select_newest_falls_back_when_highest_lacks_platform_asset() {
    let list = serde_json::json!([
        rel("v2.0.95", false, false, false),
        rel("v2.0.90", true, false, false),
        rel("v2.0.85", true, false, false),
    ]);
    let releases = parse_releases(&list.to_string()).unwrap();
    let picked = select_newest(&releases, &Version::parse("2.0.80").unwrap()).unwrap();
    assert_eq!(picked.version.to_string(), "2.0.90");
    assert!(select_asset(picked).is_ok());
}
