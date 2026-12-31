//! `language.json` 的解析/渲染与隔离目录写盘测试（不碰进程级环境变量）。

use std::fs;
use std::path::PathBuf;

use super::lang::Lang;
use super::pref;
use super::runtime::Choice;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("fz-lang-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn renders_and_parses_roundtrip() {
    let choices =
        std::iter::once(Choice::System).chain(Lang::ALL.iter().map(|lang| Choice::Lang(*lang)));
    for choice in choices {
        let text = pref::render(choice);
        assert!(!text.starts_with('\u{feff}'), "不应写 BOM");
        assert!(text.contains("\"version\": 1"), "{text}");
        assert_eq!(pref::parse(&text), Some(choice), "{text}");
    }
}

#[test]
fn parses_edge_cases() {
    assert_eq!(
        pref::parse("{\"version\":1,\"language\":\"system\"}"),
        Some(Choice::System)
    );
    assert_eq!(
        pref::parse("{\"version\":1,\"language\":\"de-AT\"}"),
        Some(Choice::Lang(Lang::De))
    );
    // 未知语言值 → 跟随系统（不报错）
    for unknown in ["xx-YY", "lt", "", "SYSTEM"] {
        let text = format!("{{\"version\":1,\"language\":\"{unknown}\"}}");
        assert_eq!(pref::parse(&text), Some(Choice::System), "{unknown}");
    }
    for bad in [
        "not json",
        "[]",
        "\"de\"",
        "{\"version\":2,\"language\":\"de\"}",
        "{\"version\":1}",
        "{\"version\":1,\"language\":123}",
        "{\"language\":\"de\"}",
    ] {
        assert_eq!(pref::parse(bad), None, "{bad}");
    }
}

#[test]
fn write_to_and_load_in_roundtrip_with_backup_and_no_leftovers() {
    let dir = temp_dir("roundtrip");
    let file = dir.join("language.json");
    assert_eq!(pref::load_in(&file), None); // 缺文件 → None（load 层映射为跟随系统）

    pref::write_to(&file, Choice::Lang(Lang::De)).unwrap();
    assert_eq!(pref::load_in(&file), Some(Choice::Lang(Lang::De)));
    assert!(!crate::store::backup_path(&file).exists());

    pref::write_to(&file, Choice::System).unwrap();
    assert_eq!(pref::load_in(&file), Some(Choice::System));
    assert_eq!(
        pref::load_in(&crate::store::backup_path(&file)),
        Some(Choice::Lang(Lang::De)),
        "备份应为上一版"
    );

    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["language.json", "language.json.bak"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_in_treats_corrupt_content_as_none() {
    let dir = temp_dir("corrupt");
    let file = dir.join("language.json");
    fs::write(&file, "{not json").unwrap();
    assert_eq!(pref::load_in(&file), None);
    fs::write(&file, "{\"version\":1,\"language\":\"zz\"}").unwrap();
    assert_eq!(pref::load_in(&file), Some(Choice::System));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn write_to_fails_cleanly_for_unusable_path() {
    let dir = temp_dir("badpath");
    let blocker = dir.join("blocker");
    fs::write(&blocker, "x").unwrap();
    let file = blocker.join("language.json");
    assert!(pref::write_to(&file, Choice::Lang(Lang::De)).is_err());
    assert!(!file.exists());
    let _ = fs::remove_dir_all(&dir);
}
