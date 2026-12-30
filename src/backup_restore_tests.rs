//! 恢复差异分类、合并、取消 0 写入与 `.restore.bak` 兜底的单元测试。
use super::*;
use crate::backup_export;
use crate::store;
pub(super) fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("fz-restore-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub(super) fn seed(dir: &Path, value: i32) {
    fs::create_dir_all(dir).unwrap();
    for name in BACKUP_FILES {
        let body = if name == "settings.json" {
            format!("{{\"name\":\"FancyZones\",\"version\":\"1.0\",\"properties\":{{\"a\":{{\"value\":{value}}},\"keep\":{{\"value\":7}}}}}}")
        } else {
            format!("{{\"file\":\"{name}\",\"value\":{value}}}")
        };
        fs::write(dir.join(name), body).unwrap();
    }
}

pub(super) fn export_from(dir: &Path, version: &str) -> PathBuf {
    let dest = backup_export::next_free_path_in(&dir.join("backups"));
    backup_export::export_to(dir, &dest, version).unwrap()
}

fn kind_of(plan: &RestorePlan, name: &str) -> DiffKind {
    plan.diffs
        .iter()
        .find(|d| d.name == name)
        .map(|d| d.kind)
        .unwrap()
}

#[test]
fn diff_classification_add_overwrite_skip() {
    let src = temp_dir("diff-src");
    let dst = temp_dir("diff-dst");
    seed(&src, 10);
    let file = export_from(&src, "2.0.114");
    // 目标仅有部分文件：settings.json 内容相同，其它缺失 → Add
    fs::write(
        dst.join("settings.json"),
        fs::read_to_string(src.join("settings.json")).unwrap(),
    )
    .unwrap();
    let plan = validate_and_plan(&file, &dst).unwrap();
    assert_eq!(kind_of(&plan, "settings.json"), DiffKind::Skip);
    assert_eq!(kind_of(&plan, "custom-layouts.json"), DiffKind::Add);
    assert_eq!(plan.add_count, 5);
    assert_eq!(plan.skip_count, 1);
    assert_eq!(plan.overwrite_count, 0);
    seed(&dst, 20);
    let plan = validate_and_plan(&file, &dst).unwrap();
    assert_eq!(kind_of(&plan, "settings.json"), DiffKind::Overwrite);
    assert_eq!(plan.overwrite_count, 6);
    assert!(plan
        .diffs
        .iter()
        .find(|d| d.name == "settings.json")
        .unwrap()
        .detail
        .contains('a'));
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn higher_app_version_missing_keys_merge_keeps_current() {
    let src = temp_dir("merge-src");
    let dst = temp_dir("merge-dst");
    seed(&src, 10);
    // 当前配置有新版字段 `newer`，备份（更高 app_version）没有 → 合并后必须保留
    fs::write(dst.join("settings.json"),
        r#"{"name":"FancyZones","version":"1.0","properties":{"a":{"value":99},"newer":{"value":42}}}"#).unwrap();
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    assert!(backup_export::is_newer_version(
        &plan.backup.app_version,
        "2.0.113"
    ));
    let summary = apply_plan(&plan, &dst, true);
    assert_eq!(summary.failed, 0);
    let merged: Value =
        serde_json::from_str(&fs::read_to_string(dst.join("settings.json")).unwrap()).unwrap();
    assert_eq!(merged["properties"]["a"]["value"], 10);
    assert_eq!(merged["properties"]["newer"]["value"], 42);
    assert_eq!(merged["properties"]["keep"]["value"], 7);
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn cancel_means_zero_writes() {
    let src = temp_dir("cancel-src");
    let dst = temp_dir("cancel-dst");
    seed(&src, 10);
    seed(&dst, 20);
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    let before: Vec<String> = BACKUP_FILES
        .iter()
        .map(|name| fs::read_to_string(dst.join(name)).unwrap())
        .collect();
    let summary = apply_plan(&plan, &dst, false);
    assert_eq!(
        (summary.applied, summary.failed, summary.skipped),
        (0, 0, 6)
    );
    let after: Vec<String> = BACKUP_FILES
        .iter()
        .map(|name| fs::read_to_string(dst.join(name)).unwrap())
        .collect();
    assert_eq!(before, after);
    assert!(!dst.join("settings.json.restore.bak").exists());
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn restore_creates_independent_restore_bak() {
    let src = temp_dir("bak-src");
    let dst = temp_dir("bak-dst");
    seed(&src, 10);
    seed(&dst, 20);
    let daily_bak = store::backup_path(&dst.join("applied-layouts.json"));
    fs::write(&daily_bak, "{\"daily\":true}").unwrap();
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    let summary = apply_plan(&plan, &dst, true);
    assert_eq!((summary.applied, summary.failed), (6, 0));
    for name in BACKUP_FILES {
        let bak = PathBuf::from(format!("{}.restore.bak", dst.join(name).display()));
        assert!(bak.exists(), "缺少 {bak:?}");
        assert!(fs::read_to_string(&bak).unwrap().contains("20"));
    }
    assert_eq!(fs::read_to_string(&daily_bak).unwrap(), "{\"daily\":true}");
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn failure_stops_immediately_and_reports_restore_bak() {
    let src = temp_dir("fail-src");
    let dst = temp_dir("fail-dst");
    seed(&src, 10);
    seed(&dst, 20);
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    // 让第一个目标文件的 .restore.bak 无法写入，立即中止且不触及后续文件
    let bak_dir = format!("{}.restore.bak", dst.join("settings.json").display());
    fs::create_dir_all(bak_dir).unwrap();
    let summary = apply_plan(&plan, &dst, true);
    assert_eq!((summary.applied, summary.failed), (0, 1));
    assert!(summary.error.unwrap().contains("settings.json.restore.bak"));
    assert!(fs::read_to_string(dst.join("custom-layouts.json"))
        .unwrap()
        .contains("20"));
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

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
