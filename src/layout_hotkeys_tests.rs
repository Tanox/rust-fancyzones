//! `layout-hotkeys.json` 读写单测：设置/覆盖/移除、重复数字键清理、删除布局清理与未知字段保留。

use std::fs;
use std::path::{Path, PathBuf};

use super::*;

const UUID_A: &str = "{11111111-2222-3333-4444-555555555555}";
const UUID_B: &str = "{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}";

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-hotkeys-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, text: &str) {
    fs::write(dir.join(FILE_NAME), text).unwrap();
}

#[test]
fn set_assigns_updates_and_clears_hotkeys() {
    let dir = temp_dir("set");
    assert_eq!(set_in(&dir, UUID_A, Some(1)).unwrap(), ());
    assert_eq!(map_in(&dir).get(&UUID_A.to_ascii_lowercase()), Some(&1));
    // 同一布局改键：旧键让位
    set_in(&dir, UUID_A, Some(0)).unwrap();
    assert_eq!(load_in(&dir), vec![(0, UUID_A.to_string())]);
    // 另一布局占用已有数字键：接管该键
    set_in(&dir, UUID_B, Some(0)).unwrap();
    assert_eq!(map_in(&dir).len(), 1);
    assert_eq!(map_in(&dir).get(&UUID_B.to_ascii_lowercase()), Some(&0));
    // 移除
    set_in(&dir, UUID_B, None).unwrap();
    assert!(map_in(&dir).is_empty());
    // 越界数字键与空 uuid 被拒绝
    assert!(set_in(&dir, UUID_A, Some(10)).is_err());
    assert!(set_in(&dir, "", Some(3)).is_err());
}

#[test]
fn set_preserves_unknown_fields_and_ignores_invalid_entries_when_loading() {
    let dir = temp_dir("preserve");
    write(
        &dir,
        r#"{
          "layout-hotkeys": [
            { "layout-id": "{11111111-2222-3333-4444-555555555555}", "key": 5, "note": "keep" },
            { "layout-id": "{X}", "key": 99 }
          ],
          "extra": { "keep": true }
        }"#,
    );
    // 无效键（99）读出时忽略
    assert_eq!(load_in(&dir), vec![(5, UUID_A.to_string())]);
    set_in(&dir, UUID_A, Some(5)).unwrap();
    let raw = fs::read_to_string(dir.join(FILE_NAME)).unwrap();
    assert!(raw.contains("\"extra\""), "顶层未知字段应保留：{raw}");
    assert!(raw.contains("\"note\""), "条目未知字段应保留：{raw}");
    // 备份文件由 store::write_verified 生成
    assert!(dir.join(format!("{FILE_NAME}.bak")).exists());
}

#[test]
fn prune_removes_only_matching_layout_and_skips_missing_file() {
    let dir = temp_dir("prune");
    // 文件不存在：静默成功且不创建文件
    prune_in(&dir, UUID_A).unwrap();
    assert!(!dir.join(FILE_NAME).exists());

    set_in(&dir, UUID_A, Some(2)).unwrap();
    set_in(&dir, UUID_B, Some(3)).unwrap();
    prune_in(&dir, UUID_A).unwrap();
    assert_eq!(load_in(&dir), vec![(3, UUID_B.to_string())]);
    // 不匹配的 uuid：不改变内容
    prune_in(&dir, UUID_A).unwrap();
    assert_eq!(load_in(&dir), vec![(3, UUID_B.to_string())]);
}
