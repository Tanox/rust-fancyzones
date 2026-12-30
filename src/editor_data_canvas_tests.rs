//! 画布分区写回单测：只改 zones、保留参考尺寸与未知字段、拒绝非画布与非法输入。

use std::fs;

use super::super::canvas::{CanvasInfo, CanvasZone};
use super::super::load_layouts_in;
use super::super::test_support::{temp_dir, write, GRID_UUID, OTHER_UUID};
use super::save_canvas_in;

fn canvas_fixture() -> String {
    format!(
        r#"{{
      "custom-layouts": [
        {{
          "uuid": "{OTHER_UUID}",
          "name": "Canvas",
          "type": "canvas",
          "extra-node": {{ "keep": true }},
          "info": {{
            "ref-width": 1920,
            "ref-height": 1080,
            "zones": [{{ "X": 0, "Y": 0, "width": 960, "height": 1080 }}],
            "sensitivity-radius": 20,
            "unknown-info": "keep"
          }}
        }}
      ]
    }}"#
    )
}

#[test]
fn save_canvas_updates_zones_and_keeps_unknown_fields() {
    let dir = temp_dir("canvas-save");
    write(&dir, "custom-layouts.json", &canvas_fixture());
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    let canvas = CanvasInfo {
        ref_w: 1920,
        ref_h: 1080,
        zones: vec![
            CanvasZone {
                x: 0,
                y: 0,
                w: 640,
                h: 1080,
            },
            CanvasZone {
                x: 640,
                y: 0,
                w: 640,
                h: 1080,
            },
        ],
    };
    save_canvas_in(&dir, OTHER_UUID, &canvas).unwrap();
    let list = load_layouts_in(&dir).unwrap();
    assert_eq!(list[0].canvas.as_ref().unwrap().zones, canvas.zones);
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(raw.contains("\"ref-width\": 1920"), "参考尺寸应保留：{raw}");
    assert!(raw.contains("extra-node") && raw.contains("unknown-info"));
    let bak =
        fs::read_to_string(format!("{}.bak", dir.join("custom-layouts.json").display())).unwrap();
    assert_eq!(bak, before, "备份应为保存前原文");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_canvas_rejects_bad_input_and_non_canvas() {
    let dir = temp_dir("canvas-bad");
    write(&dir, "custom-layouts.json", &canvas_fixture());
    let valid = CanvasInfo {
        ref_w: 1920,
        ref_h: 1080,
        zones: vec![CanvasZone {
            x: 10,
            y: 10,
            w: 100,
            h: 100,
        }],
    };
    // 空分区列表 / 退化尺寸 / 缺少布局
    let empty = CanvasInfo {
        zones: Vec::new(),
        ..valid.clone()
    };
    assert!(save_canvas_in(&dir, OTHER_UUID, &empty).is_err());
    let degenerate = CanvasInfo {
        zones: vec![CanvasZone {
            x: 0,
            y: 0,
            w: 0,
            h: 10,
        }],
        ..valid.clone()
    };
    assert!(save_canvas_in(&dir, OTHER_UUID, &degenerate).is_err());
    assert!(save_canvas_in(&dir, "{missing}", &valid).is_err());
    // 网格布局不应被画布分区写回改写
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(save_canvas_in(&dir, GRID_UUID, &valid).is_err());
    assert_eq!(
        fs::read_to_string(dir.join("custom-layouts.json")).unwrap(),
        before
    );
    let _ = fs::remove_dir_all(&dir);
}
