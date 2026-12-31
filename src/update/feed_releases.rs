//! `/releases` 列表解析与最高稳定版本选择：跳过草稿 / 预发布 / 坏条目，按语义化版本择优。

use std::cmp::Ordering;

use serde_json::Value;

use super::{parse_release_value, select_asset, Release};
use crate::update::version::Version;

/// 解析 GitHub `/releases` 数组；顶层错误对象返回明确的服务器错误。
/// 单个坏条目、draft 或 prerelease 直接跳过，不导致整体检查失败。
pub fn parse_releases(json: &str) -> Result<Vec<Release>, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("解析发布列表失败：{e}"))?;
    if let Some(msg) = value.get("message").and_then(|v| v.as_str()) {
        return Err(format!("更新服务器返回错误：{msg}"));
    }
    let items = value
        .as_array()
        .ok_or_else(|| "更新服务器返回的发布列表不是数组".to_string())?;
    let mut releases = Vec::new();
    for item in items {
        if item.get("draft").and_then(Value::as_bool).unwrap_or(false)
            || item
                .get("prerelease")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        {
            continue;
        }
        if let Ok(release) = parse_release_value(item) {
            releases.push(release);
        }
    }
    if releases.is_empty() {
        return Err("更新服务器未返回可用的稳定版本".to_string());
    }
    Ok(releases)
}

/// 版本高者优先；同版本优先含当前平台更新包的条目。
fn compare_releases(a: &Release, b: &Release) -> Ordering {
    a.version.cmp(&b.version).then_with(|| {
        usize::from(select_asset(a).is_ok()).cmp(&usize::from(select_asset(b).is_ok()))
    })
}

/// 列表中最高稳定版（用于排障提示远端最新版本）。
pub fn newest_stable(releases: &[Release]) -> Option<&Release> {
    releases.iter().max_by(|a, b| compare_releases(a, b))
}

/// 高于 `current` 且含当前平台更新包的最高稳定版；没有则返回 `None`。
/// 先过滤平台资产再选最高，避免最高版本无本地平台包时直接报错而错过次高可用版本。
pub fn select_newest<'a>(releases: &'a [Release], current: &Version) -> Option<&'a Release> {
    releases
        .iter()
        .filter(|r| r.version > *current && select_asset(r).is_ok())
        .max_by(|a, b| compare_releases(a, b))
}
