use super::*;
use std::fs;
use std::path::PathBuf;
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
    // 长度相同、内容不同：仅靠 (mtime, len) 可能漏判，内容哈希必须识别。
    // CI 的部分文件系统时间戳粒度粗，同长度改写会落在同一个 tick 内，
    // 所以这里显式把 mtime 推后，让断言只考察哈希分支（v2.0.135）。
    fs::write(&file, "bbbb").unwrap();
    let handle = fs::OpenOptions::new().write(true).open(&file).unwrap();
    handle
        .set_modified(SystemTime::now() + std::time::Duration::from_secs(2))
        .unwrap();
    assert!(watcher.scan(&dir));
    assert!(!watcher.scan(&dir));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn stale_metadata_reuses_cached_stamp() {
    let dir = temp_dir("cache");
    let file = dir.join("settings.json");
    fs::write(&file, r#"{"a":1}"#).unwrap();
    let mut watcher = Watcher::new_in(&dir);
    assert!(!watcher.scan(&dir));
    // 长度与 mtime 都没变时走缓存分支，结果必须仍然是「无变化」
    let cached = watcher.stamps[0].expect("指纹已缓存");
    assert_eq!(cached.len, 7);
    assert!(!watcher.scan(&dir));
    assert_eq!(watcher.stamps[0], Some(cached));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn identical_rewrite_only_refreshes_stamp() {
    let dir = temp_dir("same-content");
    let file = dir.join("default-layouts.json");
    fs::write(&file, "{\"same\":true}").unwrap();
    let mut watcher = Watcher::new_in(&dir);
    // 同内容重写：mtime 变了但哈希相同，不应触发重载
    fs::write(&file, "{\"same\":true}").unwrap();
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
