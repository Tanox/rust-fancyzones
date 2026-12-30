//! 网格行列百分比写回单测：只改行列百分比、保留未知字段与备份、拒绝非法输入与非网格布局。

use std::fs;

use super::super::load_layouts_in;
use super::super::test_support::{grid_fixture, temp_dir, write, GRID_UUID, OTHER_UUID};
use super::save_percents_in;

#[test]
fn save_percents_updates_ratios_and_keeps_unknown_fields() {
    let dir = temp_dir("percents");
    write(&dir, "custom-layouts.json", grid_fixture());
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();

    save_percents_in(&dir, GRID_UUID, &[4000, 6000], &[3000, 7000]).unwrap();

    let list = load_layouts_in(&dir).unwrap();
    let grid = list[0].grid.as_ref().unwrap();
    assert_eq!(grid.row_percent, vec![4000, 6000]);
    assert_eq!(grid.col_percent, vec![3000, 7000]);
    // 单元格映射等其它字段不受影响
    assert_eq!(grid.cell_map, vec![vec![0, 1], vec![2, 3]]);
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();
    assert!(raw.contains("extra-node"), "顶层未知字段应保留：{raw}");
    assert!(raw.contains("unknown-info"), "info 未知字段应保留：{raw}");
    assert!(raw.contains("\"spacing\": 0"), "其它字段应保留：{raw}");
    let bak =
        fs::read_to_string(format!("{}.bak", dir.join("custom-layouts.json").display())).unwrap();
    assert_eq!(bak, before, "备份应为保存前原文");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_percents_rejects_bad_input_and_non_grid() {
    let dir = temp_dir("percents-bad");
    write(&dir, "custom-layouts.json", grid_fixture());
    assert!(save_percents_in(&dir, GRID_UUID, &[], &[5000, 5000]).is_err());
    assert!(save_percents_in(&dir, GRID_UUID, &[5000, 5000], &[]).is_err());
    assert!(save_percents_in(&dir, GRID_UUID, &[0, 10000], &[5000, 5000]).is_err());
    assert!(save_percents_in(&dir, GRID_UUID, &[5000, 5000], &[12000, -2000]).is_err());
    assert!(save_percents_in(&dir, "{missing}", &[5000, 5000], &[5000, 5000]).is_err());
    let _ = fs::remove_dir_all(&dir);

    let canvas_dir = temp_dir("percents-canvas");
    let fixture = format!(
        r#"{{"custom-layouts":[{{"uuid":"{OTHER_UUID}","name":"Canvas","type":"canvas","info":{{"ref-width":100,"ref-height":100,"zones":[]}}}}]}}"#
    );
    write(&canvas_dir, "custom-layouts.json", &fixture);
    assert!(save_percents_in(&canvas_dir, OTHER_UUID, &[5000, 5000], &[5000, 5000]).is_err());
    assert_eq!(
        fs::read_to_string(canvas_dir.join("custom-layouts.json")).unwrap(),
        fixture,
        "非网格布局不应被改写"
    );
    let _ = fs::remove_dir_all(&canvas_dir);
}
