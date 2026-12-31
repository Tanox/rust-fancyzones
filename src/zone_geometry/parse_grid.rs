//! grid 布局解析：百分比边界归一化与 `cell-child-map` 合并（矩形校验）。

use serde_json::Value;

use crate::backend::ZoneRect;
use crate::json_util::number;

pub(crate) fn grid_zones(info: &Value) -> Vec<ZoneRect> {
    // 与 `editor_grid_parse::parse` 一致：行列上限 256，避免异常配置触发超大内存分配
    let rows = number(info.get("rows"), 0).clamp(0, 256) as usize;
    let cols = number(info.get("columns"), 0).clamp(0, 256) as usize;
    if rows == 0 || cols == 0 {
        return Vec::new();
    }
    let row_edges = edges(&int_list(info.get("rows-percentage")), rows);
    let col_edges = edges(&int_list(info.get("columns-percentage")), cols);
    let map = cell_map(info.get("cell-child-map"), rows, cols);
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

pub(crate) fn equal_edges(count: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; count + 1];
    for (i, edge) in out.iter_mut().enumerate().skip(1) {
        *edge = i as f32 / count as f32;
    }
    out[count] = 1.0;
    out
}

/// 把百分比列表转成累积边界（0.0–1.0）；长度不符或全为 0 时退化为均分，否则按实际总和归一化。
pub(super) fn edges(percents: &[i32], count: usize) -> Vec<f32> {
    if percents.len() != count {
        return equal_edges(count);
    }
    let positive: Vec<f32> = percents.iter().map(|&p| p.max(0) as f32).collect();
    let total: f32 = positive.iter().sum();
    if total <= 0.0 {
        return equal_edges(count);
    }
    let mut out = vec![0.0f32; count + 1];
    let mut acc = 0.0f32;
    for i in 0..count {
        acc += positive[i];
        out[i + 1] = (acc / total).clamp(0.0, 1.0);
    }
    out[count] = 1.0;
    out
}

fn int_list(value: Option<&Value>) -> Vec<i32> {
    value
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    item.as_i64()
                        .map(|n| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
                        .unwrap_or(0)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn cell_map(value: Option<&Value>, rows: usize, cols: usize) -> Vec<Vec<i32>> {
    if let Some(rows_value) = value.and_then(|v| v.as_array()) {
        if rows_value.len() == rows {
            let mut out = Vec::with_capacity(rows);
            let mut valid = true;
            for (r, row) in rows_value.iter().enumerate() {
                match row.as_array() {
                    Some(cells) if cells.len() == cols => {
                        out.push(
                            cells
                                .iter()
                                .enumerate()
                                .map(|(c, cell)| {
                                    cell.as_i64()
                                        .map(|n| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
                                        .unwrap_or((r * cols + c) as i32)
                                })
                                .collect(),
                        );
                    }
                    _ => {
                        valid = false;
                        break;
                    }
                }
            }
            if valid {
                return out;
            }
        }
    }
    (0..rows)
        .map(|r| (0..cols).map(|c| (r * cols + c) as i32).collect())
        .collect()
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
