//! grid 布局解析：百分比边界归一化与 `cell-child-map` 合并（矩形校验）。
//! 行列上限、整数列表与单元格表解析在 `grid_spec.rs`（与编辑器共用）。

use serde_json::Value;

use crate::backend::ZoneRect;
use crate::zone_geometry::grid_spec;

pub(crate) use crate::zone_geometry::grid_spec::{edges, equal_edges};

pub(crate) fn grid_zones(info: &Value) -> Vec<ZoneRect> {
    let Some((rows, cols)) = grid_spec::dims(info) else {
        return Vec::new();
    };
    let row_edges = edges(&grid_spec::int_list(info.get("rows-percentage")), rows);
    let col_edges = edges(&grid_spec::int_list(info.get("columns-percentage")), cols);
    let map = grid_spec::cell_map(info.get("cell-child-map"), rows, cols);
    grid_from_map(rows, cols, &row_edges, &col_edges, &map)
}

/// 按 `cell-child-map` 合并相邻同编号单元格，分区编号升序输出。
/// 同编号单元格只有构成完整矩形时才合并；非矩形组合退化为逐格独立分区。
pub(crate) fn grid_from_map(
    rows: usize,
    cols: usize,
    row_edges: &[f32],
    col_edges: &[f32],
    map: &[Vec<i32>],
) -> Vec<ZoneRect> {
    let mut grouped: Vec<(i32, Vec<(usize, usize)>)> = Vec::new();
    for (r, row) in map.iter().take(rows).enumerate() {
        for (c, &id) in row.iter().take(cols).enumerate() {
            match grouped.iter_mut().find(|(zone_id, _)| *zone_id == id) {
                Some((_, cells)) => cells.push((r, c)),
                None => grouped.push((id, vec![(r, c)])),
            }
        }
    }
    grouped.sort_by_key(|(id, _)| *id);
    let mut zones = Vec::new();
    for (_, cells) in grouped {
        zones.extend(cells_to_rects(&cells, row_edges, col_edges));
    }
    zones
}

/// 把同编号单元格转为矩形：完整矩形合并，否则逐格输出（按行列排序）。
fn cells_to_rects(cells: &[(usize, usize)], row_edges: &[f32], col_edges: &[f32]) -> Vec<ZoneRect> {
    let rect = |r0: usize, r1: usize, c0: usize, c1: usize| ZoneRect {
        left: col_edges[c0],
        top: row_edges[r0],
        right: col_edges[c1 + 1],
        bottom: row_edges[r1 + 1],
    };
    let rmin = cells.iter().map(|&(r, _)| r).min().unwrap_or(0);
    let rmax = cells.iter().map(|&(r, _)| r).max().unwrap_or(0);
    let cmin = cells.iter().map(|&(_, c)| c).min().unwrap_or(0);
    let cmax = cells.iter().map(|&(_, c)| c).max().unwrap_or(0);
    if cells.len() == (rmax - rmin + 1) * (cmax - cmin + 1) {
        return vec![rect(rmin, rmax, cmin, cmax)];
    }
    let mut sorted = cells.to_vec();
    sorted.sort_unstable();
    sorted.into_iter().map(|(r, c)| rect(r, r, c, c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rows_clamp_to_256() {
        // 异常 rows 不得让分区数量无限膨胀：clamp 后按 256 行均分，每格一个分区
        let info = json!({ "rows": 100_000, "columns": 1 });
        assert_eq!(grid_zones(&info).len(), 256);
    }

    #[test]
    fn columns_clamp_to_256() {
        let info = json!({ "rows": 1, "columns": i32::MAX });
        assert_eq!(grid_zones(&info).len(), 256);
    }

    #[test]
    fn non_positive_rows_or_columns_yield_no_zones() {
        assert!(grid_zones(&json!({ "rows": -3, "columns": 2 })).is_empty());
        assert!(grid_zones(&json!({ "rows": 2, "columns": 0 })).is_empty());
    }
}
