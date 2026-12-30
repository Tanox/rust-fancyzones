use super::*;
use crate::settings_keys::ENABLE_WARNINGS_ELEVATED_APPS;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-store-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn int_values_out_of_range_fall_back() {
    let store = Store::from_text(
        r#"{"properties":{
                "big":{"value":4294967296},
                "float":{"value":12.5},
                "float_ok":{"value":42.0},
                "text":{"value":" 77 "},
                "bad":{"value":"9999999999"}
            }}"#,
    )
    .unwrap();
    assert_eq!(store.get_int("big", -1), -1);
    assert_eq!(store.get_int("float", -1), -1);
    assert_eq!(store.get_int("float_ok", -1), 42);
    assert_eq!(store.get_int("text", -1), 77);
    assert_eq!(store.get_int("bad", -1), -1);
    let hk = Store::from_text(r#"{"properties":{"hk":{"value":{"code":4294967296}}}}"#)
        .unwrap()
        .get_hotkey("hk");
    assert_eq!(hk.code, 0);
}

#[test]
fn corrupt_main_recovers_from_backup() {
    let dir = temp_dir("recover");
    let file = dir.join("settings.json");
    let bak = backup_path(&file);
    let good = r#"{"name":"FancyZones","version":"1.0","properties":{"fancyzones_highlight_opacity":{"value":30}}}"#;
    fs::write(&file, "{ broken").unwrap();
    fs::write(&bak, good).unwrap();
    let store = Store::load_from(&file);
    assert!(store.load_error().is_none());
    assert_eq!(store.get_int("fancyzones_highlight_opacity", 50), 30);
    assert_eq!(fs::read_to_string(&file).unwrap(), good);
    // 恢复写回走校验覆盖：不改动备份、不残留临时文件
    assert_eq!(fs::read_to_string(&bak).unwrap(), good);
    assert!(!PathBuf::from(format!("{}.tmp", file.display())).exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn replace_verified_writes_and_cleans_tmp() {
    let dir = temp_dir("replace");
    let file = dir.join("settings.json");
    replace_verified(&file, "first").unwrap();
    replace_verified(&file, "second").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "second");
    assert!(!PathBuf::from(format!("{}.tmp", file.display())).exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn corrupt_main_and_backup_refuses_overwrite() {
    let dir = temp_dir("refuse");
    let file = dir.join("settings.json");
    let bak = backup_path(&file);
    fs::write(&file, "{ broken").unwrap();
    fs::write(&bak, "also broken").unwrap();
    let store = Store::load_from(&file);
    assert!(store.load_error().is_some());
    assert!(store.save().is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ broken");
    assert_eq!(fs::read_to_string(&bak).unwrap(), "also broken");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn write_verified_keeps_previous_backup_and_content() {
    let dir = temp_dir("write");
    let file = dir.join("settings.json");
    fs::write(&file, "old-content").unwrap();
    write_verified(&file, "new-content").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "new-content");
    assert_eq!(
        fs::read_to_string(backup_path(&file)).unwrap(),
        "old-content"
    );
    assert!(!PathBuf::from(format!("{}.tmp", file.display())).exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn dismiss_button_disables_warning_and_preserves_unknown_keys() {
    let initial = r#"{"name":"FancyZones","version":"1.0","properties":{"fancyzones_shiftDrag":{"value":true},"unknown_key":{"value":42}}}"#;
    let mut store = Store::from_text(initial).unwrap();
    assert!(store.get_bool(ENABLE_WARNINGS_ELEVATED_APPS, true));
    store.disable_elevated_warnings();
    assert!(!store.get_bool(ENABLE_WARNINGS_ELEVATED_APPS, true));
    assert!(store.get_bool("fancyzones_shiftDrag", false));
    assert_eq!(
        store.root["properties"]["unknown_key"]["value"].as_i64(),
        Some(42)
    );
    assert!(store.load_error().is_none());
}

#[test]
fn dismiss_button_persists_via_store_with_backup() {
    let dir = temp_dir("warn");
    let file = dir.join("settings.json");
    let initial =
        r#"{"name":"FancyZones","version":"1.0","properties":{"unknown_key":{"value":42}}}"#;
    fs::write(&file, initial).unwrap();
    let mut store = Store::load_from(&file);
    store.disable_elevated_warnings();
    store.save_to(&file).unwrap();
    assert_eq!(fs::read_to_string(backup_path(&file)).unwrap(), initial);
    assert!(!PathBuf::from(format!("{}.tmp", file.display())).exists());
    let reloaded = Store::load_from(&file);
    assert!(reloaded.load_error().is_none());
    assert!(!reloaded.get_bool(ENABLE_WARNINGS_ELEVATED_APPS, true));
    assert_eq!(
        reloaded.root["properties"]["unknown_key"]["value"].as_i64(),
        Some(42)
    );
    let _ = fs::remove_dir_all(dir);
}
