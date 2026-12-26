use super::*;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-json-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn missing_file_is_empty_array() {
    let dir = temp_dir("missing");
    assert_eq!(
        read_array_in(&dir, "applied-layouts.json", "applied-layouts"),
        Some(Vec::new())
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn truncated_or_malformed_json_is_none() {
    let dir = temp_dir("truncated");
    let file = dir.join("settings-like.json");
    fs::write(&file, r#"{"applied-layouts":[{"device":"#).unwrap();
    assert!(read_array_in(&dir, "settings-like.json", "applied-layouts").is_none());
    fs::write(&file, "{ not json").unwrap();
    assert!(read_array_in(&dir, "settings-like.json", "applied-layouts").is_none());
    fs::write(&file, r#"[1,2,3]"#).unwrap();
    assert!(read_array_in(&dir, "settings-like.json", "applied-layouts").is_none());
    fs::write(&file, r#"{"applied-layouts":"oops"}"#).unwrap();
    assert!(read_array_in(&dir, "settings-like.json", "applied-layouts").is_none());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn valid_array_filters_null_entries() {
    let dir = temp_dir("valid");
    fs::write(
        dir.join("custom-layouts.json"),
        r#"{"custom-layouts":[null,{"name":"A"}]}"#,
    )
    .unwrap();
    let items = read_array_in(&dir, "custom-layouts.json", "custom-layouts").unwrap();
    assert_eq!(items.len(), 1);
    // 缺数组键视为空数组
    assert_eq!(
        read_array_in(&dir, "custom-layouts.json", "other"),
        Some(Vec::new())
    );
    let _ = fs::remove_dir_all(dir);
}
