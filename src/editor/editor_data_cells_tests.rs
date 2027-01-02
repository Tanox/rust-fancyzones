//! 网格单元格写回单测：只改 cell-child-map、保留未知字段与备份、拒绝非网格与非法尺寸。

use std::fs;

use super::super::load_layouts_in;
use super::super::test_support::{grid_fixture, temp_dir, write, GRID_UUID, OTHER_UUID};
use super::save_cell_map_in;

#[test]
fn save_cell_map_updates_map_and_keeps_unknown_fields() {
    let dir = temp_dir("cells");
    write(&dir, "custom-layouts.json", grid_fixture());
    let before = fs::read_to_string(dir.join("custom-layouts.json")).unwrap();

    save_cell_map_in(&dir, GRID_UUID, &[vec![0, 0], vec![1, 2]]).unwrap();

    let list = load_layouts_in(&dir).unwrap();
    let grid = list[0].grid.as_ref().unwrap();
    assert_eq!(grid.cell_map, vec![vec![0, 0], vec![1, 2]]);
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
fn save_cell_map_rejects_bad_input() {
    let dir = temp_dir("cells-bad");
    write(&dir, "custom-layouts.json", grid_fixture());
    assert!(save_cell_map_in(&dir, GRID_UUID, &[]).is_err());
    assert!(save_cell_map_in(&dir, GRID_UUID, &[vec![0], vec![1, 2]]).is_err());
    assert!(save_cell_map_in(&dir, "{missing}", &[vec![0]]).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_cell_map_rejects_non_grid_layout() {
    let dir = temp_dir("cells-canvas");
    let fixture = format!(
        r#"{{"custom-layouts":[{{"uuid":"{OTHER_UUID}","name":"Canvas","type":"canvas","info":{{"ref-width":100,"ref-height":100,"zones":[]}}}}]}}"#
    );
    write(&dir, "custom-layouts.json", &fixture);
    assert!(save_cell_map_in(&dir, OTHER_UUID, &[vec![0]]).is_err());
    assert_eq!(
        fs::read_to_string(dir.join("custom-layouts.json")).unwrap(),
        fixture,
        "非网格布局不应被改写"
    );
    let _ = fs::remove_dir_all(&dir);
}
