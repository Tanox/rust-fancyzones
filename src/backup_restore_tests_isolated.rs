//! 隔离配置目录闭环验收（须显式设置 `RUST_FANCYZONES_CONFIG_DIR=.tmp/config-test`）。

use super::tests::{export_from, seed};
use super::*;
use crate::store;

/// 隔离配置目录闭环验收：必须显式设置 `RUST_FANCYZONES_CONFIG_DIR=.tmp/config-test` 后单独运行。
#[test]
#[ignore]
fn isolated_config_roundtrip() {
    let configured = std::env::var("RUST_FANCYZONES_CONFIG_DIR").unwrap_or_default();
    let normalized = configured.replace('\\', "/");
    assert!(
        normalized.ends_with(".tmp/config-test"),
        "拒绝在真实配置目录运行闭环验收：{configured}"
    );
    let dir = store::config_dir();
    seed(&dir, 11);
    let backup_path = export_from(&dir, env!("CARGO_PKG_VERSION"));
    fs::write(
        dir.join("settings.json"),
        r#"{"name":"FancyZones","version":"1.0","properties":{"a":{"value":77}}}"#,
    )
    .unwrap();
    let other = dir.join("custom-layouts.json");
    fs::write(&other, "{\"value\":99}").unwrap();
    let plan = validate_and_plan(&backup_path, &dir).unwrap();
    let summary = apply_plan(&plan, &dir, true);
    assert_eq!(
        (summary.applied, summary.skipped, summary.failed),
        (2, 4, 0)
    );
    let restored: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("settings.json")).unwrap()).unwrap();
    assert_eq!(restored["properties"]["a"]["value"], 11);
    assert_eq!(restored["properties"]["keep"]["value"], 7);
    assert!(dir.join("settings.json.restore.bak").exists());
    assert!(fs::read_to_string(&other).unwrap().contains("11"));
}
