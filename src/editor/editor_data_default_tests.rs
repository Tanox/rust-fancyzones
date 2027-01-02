//! 默认布局写回单测：设为/恢复水平与垂直默认、保留未知条目与字段、删除布局清理引用。

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::defaults_io::{default_uuids_in, defaults_file_in, reset_default_in, set_default_in};
use super::ops::delete_layout_in;
use super::test_support::{temp_dir, write, GRID_UUID, OTHER_UUID};

const HORIZONTAL: &str = "horizontal";
const VERTICAL: &str = "vertical";

fn layouts_fixture() -> String {
    format!(
        r#"{{
      "custom-layouts": [
        {{
          "uuid": "{GRID_UUID}",
          "name": "ProbeGrid",
          "type": "grid",
          "info": {{ "rows": 2, "columns": 2, "show-spacing": false, "spacing": 24, "sensitivity-radius": 20 }}
        }},
        {{
          "uuid": "{OTHER_UUID}",
          "name": "Canvas",
          "type": "canvas",
          "info": {{ "ref-width": 1920, "ref-height": 1080, "zones": [{{ "X": 0, "Y": 0, "width": 1920, "height": 1080 }}] }}
        }}
      ]
    }}"#
    )
}

fn defaults_fixture() -> String {
    format!(
        r#"{{
      "extra-root": true,
      "default-layouts": [
        {{ "monitor-configuration-type": "horizontal", "layout": {{ "uuid": "", "type": "priority-grid", "zone-count": 3 }} }},
        {{ "monitor-configuration-type": "diagonal", "layout": {{ "uuid": "{GRID_UUID}", "type": "custom" }} }}
      ]
    }}"#
    )
}

fn read_value(dir: &Path) -> Value {
    let raw = fs::read_to_string(defaults_file_in(dir)).unwrap();
    serde_json::from_str(&raw).unwrap()
}

fn entry<'a>(root: &'a Value, orient: &str) -> Option<&'a Value> {
    root["default-layouts"]
        .as_array()?
        .iter()
        .find(|n| n["monitor-configuration-type"] == orient)
}

#[test]
fn set_default_writes_custom_entry_and_preserves_other_entries() {
    let dir = temp_dir("default-set");
    write(&dir, "custom-layouts.json", &layouts_fixture());
    write(&dir, "default-layouts.json", &defaults_fixture());
    let before = fs::read_to_string(defaults_file_in(&dir)).unwrap();

    set_default_in(&dir, GRID_UUID, false).unwrap();
    let bak = fs::read_to_string(format!("{}.bak", defaults_file_in(&dir).display())).unwrap();
    assert_eq!(bak, before, "备份应为写入前原文");
    let root = read_value(&dir);
    assert_eq!(root["extra-root"], true, "未知根字段应保留");
    let items = root["default-layouts"].as_array().unwrap();
    assert_eq!(items.len(), 2, "同方向条目应被替换：{root}");
    assert_eq!(
        entry(&root, "diagonal").unwrap()["layout"]["uuid"],
        GRID_UUID
    );
    let horizontal = &entry(&root, HORIZONTAL).unwrap()["layout"];
    assert_eq!(horizontal["uuid"], GRID_UUID);
    assert_eq!(horizontal["type"], "custom");
    assert_eq!(horizontal["show-spacing"], false);
    assert_eq!(horizontal["spacing"], 24);

    // 画布布局：只有 uuid / type，不带网格间距字段；设为垂直默认
    set_default_in(&dir, OTHER_UUID, true).unwrap();
    let root = read_value(&dir);
    let vertical = &entry(&root, VERTICAL).unwrap()["layout"];
    assert_eq!(vertical["uuid"], OTHER_UUID);
    assert_eq!(vertical["type"], "custom");
    assert!(
        vertical.get("spacing").is_none(),
        "画布默认不应写间距：{vertical}"
    );
    assert!(entry(&root, HORIZONTAL).is_some(), "另一方向条目应保留");
    assert_eq!(
        default_uuids_in(&dir),
        (Some(GRID_UUID.to_string()), Some(OTHER_UUID.to_string()))
    );

    // 恢复水平默认：只移除水平条目
    reset_default_in(&dir, false).unwrap();
    let root = read_value(&dir);
    assert!(entry(&root, HORIZONTAL).is_none());
    assert!(entry(&root, VERTICAL).is_some());
    assert!(entry(&root, "diagonal").is_some(), "未知配置类型条目应保留");
    assert_eq!(default_uuids_in(&dir), (None, Some(OTHER_UUID.to_string())));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn set_default_creates_file_and_rejects_bad_input() {
    let dir = temp_dir("default-init");
    reset_default_in(&dir, true).unwrap();
    assert!(!defaults_file_in(&dir).exists(), "恢复默认不应创建缺失文件");
    write(&dir, "custom-layouts.json", &layouts_fixture());
    assert!(set_default_in(&dir, "  ", false).is_err());
    assert!(set_default_in(&dir, "{missing}", false).is_err());
    assert!(!defaults_file_in(&dir).exists(), "失败时不应落盘");
    set_default_in(&dir, GRID_UUID, true).unwrap();
    assert_eq!(default_uuids_in(&dir), (None, Some(GRID_UUID.to_string())));
    write(&dir, "default-layouts.json", r#"{"default-layouts": {}}"#);
    assert!(
        set_default_in(&dir, GRID_UUID, false).is_err(),
        "非数组不应被覆盖"
    );
    assert_eq!(
        fs::read_to_string(defaults_file_in(&dir)).unwrap(),
        r#"{"default-layouts": {}}"#
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn delete_layout_clears_referencing_defaults() {
    let dir = temp_dir("default-del");
    write(&dir, "custom-layouts.json", &layouts_fixture());
    set_default_in(&dir, GRID_UUID, false).unwrap();
    set_default_in(&dir, OTHER_UUID, true).unwrap();

    delete_layout_in(&dir, GRID_UUID).unwrap();

    let root = read_value(&dir);
    assert!(
        entry(&root, HORIZONTAL).is_none(),
        "已删除布局的默认条目应移除：{root}"
    );
    assert_eq!(
        entry(&root, VERTICAL).unwrap()["layout"]["uuid"],
        OTHER_UUID
    );
    assert_eq!(default_uuids_in(&dir), (None, Some(OTHER_UUID.to_string())));
    // 无默认文件时删除布局不受影响
    let empty = temp_dir("default-del-none");
    write(&empty, "custom-layouts.json", &layouts_fixture());
    delete_layout_in(&empty, GRID_UUID).unwrap();
    assert!(!defaults_file_in(&empty).exists());
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&empty);
}

#[test]
fn default_uuids_ignores_builtin_and_broken_files() {
    let dir = temp_dir("default-read");
    assert_eq!(default_uuids_in(&dir), (None, None), "缺失文件返回空");
    write(
        &dir,
        "default-layouts.json",
        &format!(
            r#"{{
          "default-layouts": [
            {{ "monitor-configuration-type": "horizontal", "layout": {{ "uuid": "", "type": "priority-grid" }} }},
            {{ "monitor-configuration-type": "vertical", "layout": {{ "uuid": "{OTHER_UUID}", "type": "custom" }} }},
            {{ "monitor-configuration-type": "diagonal", "layout": {{ "uuid": "{GRID_UUID}", "type": "custom" }} }},
            {{ "monitor-configuration-type": "horizontal" }}
          ]
        }}"#
        ),
    );
    // 内置默认（空 uuid）不算自定义默认；未知方向忽略；缺 layout 的条目跳过
    assert_eq!(default_uuids_in(&dir), (None, Some(OTHER_UUID.to_string())));
    write(&dir, "default-layouts.json", "{not json");
    assert_eq!(default_uuids_in(&dir), (None, None), "损坏文件返回空");
    let _ = fs::remove_dir_all(&dir);
}
