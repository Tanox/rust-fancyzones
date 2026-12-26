use super::*;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-watch-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn scan_detects_same_length_rewrite() {
    let dir = temp_dir("samelen");
    let watcher_before = Watcher::new_in(&dir);
    let file = dir.join("settings.json");
    fs::write(&file, "aaaa").unwrap();
    let mut watcher = watcher_before;
    assert!(watcher.scan(&dir));
    assert!(!watcher.scan(&dir));
    // 长度相同、内容不同：仅靠 (mtime, len) 可能漏判，内容哈希必须识别
    fs::write(&file, "bbbb").unwrap();
    assert!(watcher.scan(&dir));
    assert!(!watcher.scan(&dir));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn scan_retriggers_after_partial_then_complete_write() {
    let dir = temp_dir("partial");
    let mut watcher = Watcher::new_in(&dir);
    let file = dir.join("applied-layouts.json");
    // 模拟覆盖写盘期间读到半截内容
    fs::write(&file, r#"{"applied-layouts":[{"dev"#).unwrap();
    assert!(watcher.scan(&dir));
    assert!(!watcher.scan(&dir));
    // 写入完成：内容再次变化，必须重新触发重载
    fs::write(&file, r#"{"applied-layouts":[{"device":{}}]}"#).unwrap();
    assert!(watcher.scan(&dir));
    assert!(!watcher.scan(&dir));
    let _ = fs::remove_dir_all(dir);
}
