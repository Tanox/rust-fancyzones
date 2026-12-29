//! 编辑器数据层单测：读写往返、未知字段保留、画布不改间距、已套用条目同步与拒绝非法输入。

use std::fs;
use std::path::{Path, PathBuf};

use super::{load_layouts_in, save_edit_in, MIN_SPACING};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-editor-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, name: &str, text: &str) {
    fs::write(dir.join(name), text).unwrap();
}

const GRID_UUID: &str = "{11111111-2222-3333-4444-555555555555}";
const OTHER_UUID: &str = "{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}";

fn grid_fixture() -> &'static str {
    r#"{
      "custom-layouts": [
        {
          "uuid": "{11111111-2222-3333-4444-555555555555}",
          "name": "ProbeGrid",
          "type": "grid",
          "extra-node": { "keep": true },
          "info": {
            "rows": 2,
            "columns": 2,
            "rows-percentage": [5000, 5000],
            "columns-percentage": [5000, 5000],
            "cell-child-map": [[0, 1], [2, 3]],
            "show-spacing": true,
            "spacing": 0,
            "sensitivity-radius": 20,
            "unknown-info": "keep"
          }
        }
      ]
    }"#
}

fn applied_fixture() -> String {
    format!(
        r#"{{
      "applied-layouts": [
        {{
          "device": {{ "monitor": "PROBE", "monitor-number": 1 }},
          "applied-layout": {{ "uuid": "{GRID_UUID}", "type": "custom", "show-spacing": true, "spacing": 0 }}
        }},
        {{
          "device": {{ "monitor": "OTHER", "monitor-number": 2 }},
          "applied-layout": {{ "uuid": "{OTHER_UUID}", "type": "custom", "show-spacing": false, "spacing": 16 }}
        }}
      ]
    }}"#
    )
}

#[test]
fn save_updates_grid_and_preserves_unknown_fields() {
    let dir = temp_dir("grid");
    write(&dir, "custom-layouts.json", grid_fixture());
    write(&dir, "applied-layouts.json", &applied_fixture());
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();

    save_edit_in(&dir, GRID_UUID, " Renamed ", 28).unwrap();

    let list = load_layouts_in(&dir).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Renamed");
    assert_eq!(list[0].spacing, 28);
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(raw.contains("extra-node"), "顶层未知字段应保留：{raw}");
    assert!(raw.contains("unknown-info"), "info 未知字段应保留：{raw}");
    assert!(raw.contains("\"rows\": 2"), "rows 应保留：{raw}");
    let bak =
        fs::read_to_string(format!("{}.bak", dir.join("custom-layouts.json").display())).unwrap();
    assert_eq!(bak, before, "备份应为保存前原文");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_syncs_only_matching_applied_entries() {
    let dir = temp_dir("applied");
    write(&dir, "custom-layouts.json", grid_fixture());
    write(&dir, "applied-layouts.json", &applied_fixture());

    save_edit_in(&dir, GRID_UUID, "ProbeGrid", 33).unwrap();

    let root: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("applied-layouts.json")).unwrap())
            .unwrap();
    let items = root["applied-layouts"].as_array().unwrap();
    assert_eq!(items[0]["applied-layout"]["spacing"], 33);
    assert_eq!(items[0]["applied-layout"]["show-spacing"], true);
    assert_eq!(items[1]["applied-layout"]["spacing"], 16);
    assert_eq!(items[1]["applied-layout"]["show-spacing"], false);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn canvas_layout_only_updates_name() {
    let dir = temp_dir("canvas");
    let fixture = format!(
        r#"{{"custom-layouts":[{{"uuid":"{OTHER_UUID}","name":"Old","type":"canvas","info":{{"ref-width":100,"ref-height":100,"zones":[{{"X":0,"Y":0,"width":50,"height":50}}]}}}}]}}"#
    );
    write(&dir, "custom-layouts.json", &fixture);
    write(&dir, "applied-layouts.json", &applied_fixture());

    save_edit_in(&dir, OTHER_UUID, "New", 40).unwrap();

    let list = load_layouts_in(&dir).unwrap();
    assert_eq!(list[0].name, "New");
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(!raw.contains("\"spacing\""), "画布布局不应写入间距：{raw}");
    let applied = fs::read_to_string(dir.join("applied-layouts.json")).unwrap();
    assert!(
        applied.contains("\"spacing\": 16"),
        "画布布局不应改动已套用间距"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_rejects_bad_input_and_missing_layout() {
    let dir = temp_dir("reject");
    write(&dir, "custom-layouts.json", grid_fixture());
    assert!(save_edit_in(&dir, GRID_UUID, "   ", 0).is_err());
    assert!(save_edit_in(&dir, GRID_UUID, "ok", MIN_SPACING - 1).is_err());
    assert!(save_edit_in(&dir, "{missing}", "ok", 0).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_loads_as_empty() {
    let dir = temp_dir("empty");
    assert!(load_layouts_in(&dir).unwrap().is_empty());
    let _ = fs::remove_dir_all(&dir);
}
