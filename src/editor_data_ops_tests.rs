//! 编辑器数据层新增/删除布局单测：默认 2×2 模板、UUID 唯一性与格式、文件缺失初始化、删除清理已套用条目。

use std::fs;

use super::load_layouts_in;
use super::ops::{add_layout_from_in, add_layout_in, delete_layout_in};
use super::test_support::{applied_fixture, grid_fixture, temp_dir, write, GRID_UUID, OTHER_UUID};

fn assert_uuid_v4(uuid: &str) {
    assert_eq!(uuid.len(), 38, "GUID 长度应为 38：{uuid}");
    assert!(
        uuid.starts_with('{') && uuid.ends_with('}'),
        "GUID 应带花括号：{uuid}"
    );
    let bytes = uuid.as_bytes();
    for &pos in &[9usize, 14, 19, 24] {
        assert_eq!(bytes[pos], b'-', "GUID 第 {pos} 位应为连字符：{uuid}");
    }
    assert_eq!(bytes[15], b'4', "GUID 版本位应为 4：{uuid}");
    assert!(
        (b'8'..=b'B').contains(&bytes[20]),
        "GUID 变体位应为 8/9/A/B：{uuid}"
    );
    assert!(
        uuid[1..37]
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b'-'),
        "GUID 应为大写十六进制：{uuid}"
    );
}

#[test]
fn add_layout_appends_default_grid_and_preserves_existing() {
    let dir = temp_dir("add");
    write(&dir, "custom-layouts.json", grid_fixture());
    write(&dir, "applied-layouts.json", &applied_fixture());
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    let applied_before = fs::read_to_string(dir.join("applied-layouts.json")).unwrap();

    let added = add_layout_in(&dir, " 新布局 1 ").unwrap();

    assert_eq!(added.name, "新布局 1");
    assert_eq!(added.kind, "grid");
    assert_eq!(added.spacing, 16);
    assert!(added.show_spacing);
    assert_eq!(added.sensitivity_radius, 20);
    assert_uuid_v4(&added.uuid);
    let list = load_layouts_in(&dir).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "ProbeGrid");
    assert_eq!(list[1], added);
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(
        raw.contains("extra-node"),
        "已有条目的未知字段应保留：{raw}"
    );
    assert!(raw.contains("unknown-info"), "info 未知字段应保留：{raw}");
    assert!(raw.contains("\"rows\": 2"), "已有网格字段应保留：{raw}");
    let bak =
        fs::read_to_string(format!("{}.bak", dir.join("custom-layouts.json").display())).unwrap();
    assert_eq!(bak, before, "备份应为新增前原文");
    assert_eq!(
        fs::read_to_string(dir.join("applied-layouts.json")).unwrap(),
        applied_before,
        "新增布局不应改动已套用条目"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn add_layout_initializes_missing_file_with_default_template() {
    let dir = temp_dir("init");
    let added = add_layout_in(&dir, "First").unwrap();
    let list = load_layouts_in(&dir).unwrap();
    assert_eq!(list, vec![added.clone()]);
    let root: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("custom-layouts.json")).unwrap())
            .unwrap();
    let info = &root["custom-layouts"][0]["info"];
    assert_eq!(info["rows"], 2);
    assert_eq!(info["columns"], 2);
    assert_eq!(info["rows-percentage"], serde_json::json!([5000, 5000]));
    assert_eq!(info["columns-percentage"], serde_json::json!([5000, 5000]));
    assert_eq!(info["cell-child-map"], serde_json::json!([[0, 1], [2, 3]]));
    assert_eq!(info["show-spacing"], true);
    assert_eq!(info["spacing"], 16);
    assert_eq!(info["sensitivity-radius"], 20);
    assert_eq!(root["custom-layouts"][0]["uuid"], added.uuid);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn add_layout_generates_unique_v4_uuids() {
    let dir = temp_dir("uuid");
    let first = add_layout_in(&dir, "相同名称").unwrap();
    let second = add_layout_in(&dir, "相同名称").unwrap();
    assert_ne!(
        first.uuid.to_ascii_lowercase(),
        second.uuid.to_ascii_lowercase(),
        "连续新增的 UUID 不应重复"
    );
    assert_uuid_v4(&first.uuid);
    assert_uuid_v4(&second.uuid);
    assert_eq!(load_layouts_in(&dir).unwrap().len(), 2);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn delete_layout_removes_item_and_prunes_applied_entries() {
    let dir = temp_dir("del");
    write(&dir, "custom-layouts.json", grid_fixture());
    write(&dir, "applied-layouts.json", &applied_fixture());
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();

    delete_layout_in(&dir, GRID_UUID).unwrap();

    assert!(load_layouts_in(&dir).unwrap().is_empty());
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(!raw.contains(GRID_UUID), "已删除布局应消失：{raw}");
    let bak =
        fs::read_to_string(format!("{}.bak", dir.join("custom-layouts.json").display())).unwrap();
    assert_eq!(bak, before, "备份应为删除前原文");
    let applied: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("applied-layouts.json")).unwrap())
            .unwrap();
    let items = applied["applied-layouts"].as_array().unwrap();
    assert_eq!(items.len(), 1, "应只移除引用被删布局的条目");
    assert_eq!(items[0]["applied-layout"]["uuid"], OTHER_UUID);
    assert_eq!(items[0]["applied-layout"]["show-spacing"], false);
    assert_eq!(items[0]["device"]["monitor-number"], 2);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn delete_keeps_other_layout_unknown_fields_and_missing_applied_is_ok() {
    let dir = temp_dir("del-keep");
    write(&dir, "custom-layouts.json", grid_fixture());
    let added = add_layout_in(&dir, "Second").unwrap();
    delete_layout_in(&dir, &added.uuid).unwrap();
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(raw.contains("extra-node") && raw.contains("unknown-info"));
    assert!(!raw.contains(&added.uuid));
    assert_eq!(load_layouts_in(&dir).unwrap().len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn add_and_delete_reject_bad_input() {
    let dir = temp_dir("reject");
    assert!(add_layout_in(&dir, "   ").is_err());
    write(&dir, "custom-layouts.json", r#"{"custom-layouts": {}}"#);
    assert!(add_layout_in(&dir, "ok").is_err(), "非数组不应被覆盖");
    assert_eq!(
        fs::read_to_string(dir.join("custom-layouts.json")).unwrap(),
        r#"{"custom-layouts": {}}"#
    );
    write(&dir, "custom-layouts.json", grid_fixture());
    assert!(delete_layout_in(&dir, "  ").is_err());
    assert!(delete_layout_in(&dir, "{missing}").is_err());
    delete_layout_in(&dir, GRID_UUID).unwrap();
    assert!(delete_layout_in(&dir, GRID_UUID).is_err(), "重复删除应报错");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn add_layout_from_template_builds_grid_shape_and_falls_back() {
    let dir = temp_dir("tpl");
    let added = add_layout_from_in(&dir, 2, "三列").unwrap();
    assert_eq!(added.kind, "grid");
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    let root: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let info = &root["custom-layouts"][0]["info"];
    assert_eq!(info["rows"], 1);
    assert_eq!(info["columns"], 3);
    assert_eq!(
        info["columns-percentage"],
        serde_json::json!([3333, 3333, 3334])
    );
    assert_eq!(info["cell-child-map"], serde_json::json!([[0, 1, 2]]));
    // 越界模板下标回退默认 2×2 网格
    let fallback = add_layout_from_in(&dir, 99, "回退").unwrap();
    let list = load_layouts_in(&dir).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[1], fallback);
    assert_eq!(fallback.uuid, list[1].uuid);
    let _ = fs::remove_dir_all(&dir);
}
