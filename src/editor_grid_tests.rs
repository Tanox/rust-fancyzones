//! 网格单元格模型单测：info 解析容错、百分比命中、选区闭包、合并/拆分与编号归一。

use serde_json::json;
use windows::Win32::Foundation::RECT;

use super::ops::closure;
use super::*;

fn grid(rows: usize, cols: usize, map: Vec<Vec<i32>>) -> GridInfo {
    let row_percent = crate::editor_templates::equal_percent(rows);
    let col_percent = crate::editor_templates::equal_percent(cols);
    GridInfo {
        rows,
        cols,
        row_percent,
        col_percent,
        cell_map: map,
    }
}

#[test]
fn parse_reads_info_and_falls_back_on_missing_parts() {
    assert!(parse(&json!({})).is_none());
    assert!(parse(&json!({"rows": 0, "columns": 3})).is_none());

    let fallback = parse(&json!({"rows": 2, "columns": 3})).unwrap();
    assert_eq!(fallback.row_percent, vec![5000, 5000]);
    assert_eq!(fallback.col_percent, vec![3333, 3333, 3334]);
    assert_eq!(fallback.cell_map, vec![vec![0, 1, 2], vec![3, 4, 5]]);

    let custom = parse(&json!({
        "rows": 2,
        "columns": 2,
        "rows-percentage": [3000, 7000],
        "columns-percentage": [2500, 7500],
        "cell-child-map": [[5, 9], [5, 9]]
    }))
    .unwrap();
    assert_eq!(custom.row_percent, vec![3000, 7000]);
    assert_eq!(custom.col_percent, vec![2500, 7500]);
    assert_eq!(custom.cell_map, vec![vec![0, 1], vec![0, 1]]);

    // 形状不符的 cell-child-map 回退行优先编号
    let broken = parse(&json!({
        "rows": 2,
        "columns": 2,
        "cell-child-map": [[0, 1]]
    }))
    .unwrap();
    assert_eq!(broken.cell_map, vec![vec![0, 1], vec![2, 3]]);
}

#[test]
fn cell_at_respects_percentage_edges_and_rejects_outside() {
    let mut gi = grid(2, 2, vec![vec![0, 1], vec![2, 3]]);
    gi.row_percent = vec![2500, 7500];
    gi.col_percent = vec![4000, 6000];
    assert_eq!(cell_at(&gi, 0.2, 0.1), Some((0, 0)));
    assert_eq!(cell_at(&gi, 0.5, 0.1), Some((0, 1)));
    assert_eq!(cell_at(&gi, 0.5, 0.5), Some((1, 1)));
    // 边界值归右侧/下侧单元格，左开右闭容忍浮点误差
    assert_eq!(cell_at(&gi, 0.35, 0.3), Some((1, 0)));
    assert_eq!(cell_at(&gi, 0.4, 0.25), Some((1, 1)));
    assert_eq!(cell_at(&gi, 1.0, 1.0), Some((1, 1)));
    assert_eq!(cell_at(&gi, -0.01, 0.5), None);
    assert_eq!(cell_at(&gi, 0.5, 1.2), None);
}

#[test]
fn closure_expands_to_whole_zones() {
    // 顶行合并为一个分区（0），底行两个独立分区
    let gi = grid(2, 2, vec![vec![0, 0], vec![1, 2]]);
    // 只选右上格：会碰到顶行合并分区的左半部分，闭包扩到整行
    let sel = CellRect::between((0, 1), (0, 1));
    assert_eq!(closure(&gi, sel), CellRect::between((0, 0), (0, 1)));
    // 选底行两格：只覆盖两个完整分区，不扩大到顶行
    let bottom = CellRect::between((1, 0), (1, 1));
    assert_eq!(closure(&gi, bottom), bottom);
}

#[test]
fn merge_combines_selected_zones_and_ignores_single_zone() {
    let gi = grid(2, 2, vec![vec![0, 0], vec![1, 2]]);
    let merged = merge(&gi, CellRect::between((1, 0), (1, 1))).unwrap();
    assert_eq!(merged, vec![vec![0, 0], vec![1, 1]]);
    // 已是单个分区（顶行）→ 无需变更
    assert_eq!(merge(&gi, CellRect::between((0, 0), (0, 1))), None);
    // 单选单元格 → 无需变更
    assert_eq!(merge(&gi, CellRect::between((1, 0), (1, 0))), None);
    // 跨分区选择时闭包会先扩成完整分区再合并
    let closure_merge = merge(&gi, CellRect::between((0, 1), (1, 0))).unwrap();
    assert_eq!(closure_merge, vec![vec![0, 0], vec![0, 0]]);
}

#[test]
fn split_restores_single_cells_from_merged_zone() {
    let gi = grid(2, 2, vec![vec![0, 0], vec![1, 2]]);
    let split_map = split(&gi, 0, 1).unwrap();
    assert_eq!(split_map, vec![vec![0, 1], vec![2, 3]]);
    // 单格分区无需拆分
    assert_eq!(split(&gi, 1, 0), None);
    assert_eq!(split(&gi, 9, 9), None);
}

#[test]
fn selection_rect_maps_closure_into_work_rect() {
    let mut gi = grid(2, 2, vec![vec![0, 0], vec![1, 2]]);
    gi.row_percent = vec![5000, 5000];
    gi.col_percent = vec![5000, 5000];
    let work = RECT {
        left: 100,
        top: 50,
        right: 300,
        bottom: 250,
    };
    // 右下格 → 底行整行（闭包不扩大）在 2x2 中只占右下格；这里选底行两格
    let bottom = selection_rect(&gi, CellRect::between((1, 0), (1, 1)), work);
    assert_eq!(
        (bottom.left, bottom.top, bottom.right, bottom.bottom),
        (100, 150, 300, 250)
    );
    // 右上格闭包扩到顶行
    let top = selection_rect(&gi, CellRect::between((0, 1), (0, 1)), work);
    assert_eq!(
        (top.left, top.top, top.right, top.bottom),
        (100, 50, 300, 150)
    );
}

#[test]
fn normalize_renumbers_by_first_appearance() {
    let map = vec![vec![7, 4], vec![7, 9]];
    assert_eq!(normalize(&map), vec![vec![0, 1], vec![0, 2]]);
}
