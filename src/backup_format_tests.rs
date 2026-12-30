//! 备份格式、checksum、版本校验与导出命名/列表的单元测试。

use super::*;
use crate::backup_export;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("fz-fmt-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn seed(dir: &Path) {
    for name in BACKUP_FILES {
        fs::write(
            dir.join(name),
            format!("{{\"file\":\"{name}\",\"value\":1}}"),
        )
        .unwrap();
    }
}

#[test]
fn fnv_basis_and_canonical_checksum() {
    assert_eq!(fnv1a64_hex(b""), "cbf29ce484222325");
    assert_eq!(
        entry_checksum("{\"a\":1,\"b\":2}").unwrap(),
        entry_checksum("{\"a\": 1,\n\"b\": 2}").unwrap()
    );
    assert!(entry_checksum("{broken").is_err());
}

#[test]
fn build_and_parse_roundtrip_covers_six_files() {
    let dir = temp_dir("roundtrip");
    seed(&dir);
    let text = build_backup(&dir, "2.0.114").unwrap();
    let backup = parse_backup(&text).unwrap();
    assert_eq!(backup.format, FORMAT);
    assert_eq!(backup.format_version, 1);
    assert_eq!(backup.app_version, "2.0.114");
    assert_eq!(backup.source, SOURCE);
    assert_eq!(backup.entries.len(), 6);
    let stamp = &backup.created_at;
    assert_eq!(stamp.len(), 25);
    assert!(stamp.contains('T') && (stamp.contains('+') || stamp.contains('-')));
    assert!(stamp.get(19..20) == Some("+") || stamp.get(19..20) == Some("-"));
    assert_eq!(
        backup.entries["settings.json"].content,
        fs::read_to_string(dir.join("settings.json")).unwrap()
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn rejects_tampered_checksum_and_content() {
    let dir = temp_dir("tamper");
    seed(&dir);
    let mut value: Value = serde_json::from_str(&build_backup(&dir, "2.0.114").unwrap()).unwrap();
    value["entries"]["settings.json"]["content"] =
        Value::String("{\"file\":\"settings.json\",\"value\":99}".into());
    let err = parse_backup(&value.to_string()).unwrap_err();
    assert!(err.contains("校验和不匹配"), "{err}");
    let mut value: Value = serde_json::from_str(&build_backup(&dir, "2.0.114").unwrap()).unwrap();
    value["entries"]["settings.json"]["checksum"] = Value::String("0000000000000000".into());
    let err = parse_backup(&value.to_string()).unwrap_err();
    assert!(err.contains("校验和不匹配"), "{err}");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn rejects_invalid_json_foreign_format_and_future_version() {
    assert!(parse_backup("{broken").unwrap_err().contains("合法 JSON"));
    assert!(parse_backup("[]").unwrap_err().contains("不是对象"));
    let dir = temp_dir("reject");
    seed(&dir);
    let mut value: Value = serde_json::from_str(&build_backup(&dir, "2.0.114").unwrap()).unwrap();
    value["format"] = Value::String("other-app".into());
    assert!(parse_backup(&value.to_string())
        .unwrap_err()
        .contains("不是本应用"));
    let mut value: Value = serde_json::from_str(&build_backup(&dir, "2.0.114").unwrap()).unwrap();
    value["format_version"] = Value::from(2);
    let err = parse_backup(&value.to_string()).unwrap_err();
    assert!(err.contains("高于当前支持"), "{err}");
    let mut value: Value = serde_json::from_str(&build_backup(&dir, "2.0.114").unwrap()).unwrap();
    value["entries"]["evil.txt"] = Value::Object(serde_json::Map::new());
    assert!(parse_backup(&value.to_string())
        .unwrap_err()
        .contains("未知的配置项"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn build_backup_skips_missing_and_errors_when_empty() {
    let dir = temp_dir("missing");
    fs::write(dir.join("settings.json"), "{\"a\":1}").unwrap();
    let backup = parse_backup(&build_backup(&dir, "2.0.114").unwrap()).unwrap();
    assert_eq!(backup.entries.len(), 1);
    let empty = temp_dir("empty");
    assert!(build_backup(&empty, "2.0.114")
        .unwrap_err()
        .contains("没有可备份"));
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(empty);
}

#[test]
fn export_dedupes_names_and_lists_newest_first() {
    let cfg = temp_dir("export-cfg");
    let out = temp_dir("export-out");
    seed(&cfg);
    let mut dests = Vec::new();
    for _ in 0..3 {
        let dest = backup_export::next_free_path_in(&out);
        backup_export::export_to(&cfg, &dest, "2.0.114").unwrap();
        dests.push(dest);
    }
    fs::write(out.join("notes.txt"), "ignore").unwrap();
    let list = backup_export::list_backups_in(&out);
    assert_eq!(list.len(), 3);
    // 三次导出可能跨越秒边界：按实际生成顺序断言「最新在前」，不假定同秒 -2/-3 后缀。
    for (info, dest) in list.iter().zip(dests.iter().rev()) {
        assert_eq!(info.name, dest.file_name().unwrap().to_string_lossy());
    }
    assert_eq!(list[0].app_version, "2.0.114");
    assert!(!list[0].created_at.is_empty());
    assert!(backup_export::is_newer_version("2.0.114", "2.0.113"));
    assert!(!backup_export::is_newer_version("2.0.112", "2.0.113"));
    let _ = fs::remove_dir_all(cfg);
    let _ = fs::remove_dir_all(out);
}
