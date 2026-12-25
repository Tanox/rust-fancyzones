//! 自定义布局（grid / canvas）解析为归一化分区矩形。

use serde_json::Value;

use crate::backend::ZoneRect;
use crate::json_util::{number, text};

/// 百分比基准：本体 `rows-percentage` / `columns-percentage` 以 10000 表示 100%。
pub(super) const PERCENT_SCALE: f32 = 10000.0;

/// 解析 `custom-layouts.json` 的一条布局定义（grid 或 canvas）。
pub(super) fn custom_zones(node: &Value) -> Vec<ZoneRect> {
    let kind = text(node.get("type")).to_ascii_lowercase();
    let Some(info) = node.get("info") else {
        return Vec::new();
    };
    match kind.as_str() {
        "grid" => grid_zones(info),
        "canvas" => canvas_zones(info),
        _ => Vec::new(),
    }
}

pub(super) fn grid_zones(info: &Value) -> Vec<ZoneRect> {
    let rows = number(info.get("rows"), 0).max(0) as usize;
    let cols = number(info.get("columns"), 0).max(0) as usize;
    if rows == 0 || cols == 0 {
        return Vec::new();
    }
    let row_edges = edges(&int_list(info.get("rows-percentage")), rows);
    let col_edges = edges(&int_list(info.get("columns-percentage")), cols);
    let map = cell_map(info.get("cell-child-map"), rows, cols);
    grid_from_map(rows, cols, &row_edges, &col_edges, &map)
}

/// 按 `cell-child-map` 合并相邻同编号单元格，分区编号升序输出。
pub(super) fn grid_from_map(
    rows: usize,
    cols: usize,
    row_edges: &[f32],
    col_edges: &[f32],
    map: &[Vec<i32>],
) -> Vec<ZoneRect> {
    let mut zones: Vec<(i32, ZoneRect)> = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let id = map[r][c];
            let cell = ZoneRect {
                left: col_edges[c],
                top: row_edges[r],
                right: col_edges[c + 1],
                bottom: row_edges[r + 1],
            };
            match zones.iter_mut().find(|(zone_id, _)| *zone_id == id) {
                Some((_, zone)) => {
                    zone.left = zone.left.min(cell.left);
                    zone.top = zone.top.min(cell.top);
                    zone.right = zone.right.max(cell.right);
                    zone.bottom = zone.bottom.max(cell.bottom);
                }
                None => zones.push((id, cell)),
            }
        }
    }
    zones.sort_by_key(|(id, _)| *id);
    zones.into_iter().map(|(_, zone)| zone).collect()
}

pub(super) fn canvas_zones(info: &Value) -> Vec<ZoneRect> {
    let ref_width = number(info.get("ref-width"), 0).max(0) as f32;
    let ref_height = number(info.get("ref-height"), 0).max(0) as f32;
    let raw: Vec<(f32, f32, f32, f32)> = info
        .get("zones")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|zone| {
                    let x = number(zone.get("X").or_else(|| zone.get("x")), 0) as f32;
                    let y = number(zone.get("Y").or_else(|| zone.get("y")), 0) as f32;
                    let width = number(zone.get("width"), 0) as f32;
                    let height = number(zone.get("height"), 0) as f32;
                    if width <= 0.0 || height <= 0.0 {
                        None
                    } else {
                        Some((x, y, width, height))
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    if raw.is_empty() {
        return Vec::new();
    }
    let max_x = raw
        .iter()
        .map(|(x, _, width, _)| x + width)
        .fold(0.0f32, f32::max);
    let max_y = raw
        .iter()
        .map(|(_, y, _, height)| y + height)
        .fold(0.0f32, f32::max);
    let ref_w = if ref_width > 0.0 { ref_width } else { max_x };
    let ref_h = if ref_height > 0.0 { ref_height } else { max_y };
    if ref_w <= 0.0 || ref_h <= 0.0 {
        return Vec::new();
    }
    raw.into_iter()
        .map(|(x, y, width, height)| ZoneRect {
            left: (x / ref_w).clamp(0.0, 1.0),
            top: (y / ref_h).clamp(0.0, 1.0),
            right: ((x + width) / ref_w).clamp(0.0, 1.0),
            bottom: ((y + height) / ref_h).clamp(0.0, 1.0),
        })
        .collect()
}

fn int_list(value: Option<&Value>) -> Vec<i32> {
    value
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_i64().map(|n| n as i32).unwrap_or(0))
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn equal_edges(count: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; count + 1];
    for (i, edge) in out.iter_mut().enumerate().skip(1) {
        *edge = i as f32 / count as f32;
    }
    out[count] = 1.0;
    out
}

/// 把百分比列表转成累积边界（0.0–1.0）；长度不符或全为 0 时退化为均分。
fn edges(percents: &[i32], count: usize) -> Vec<f32> {
    let valid = percents.len() == count && percents.iter().any(|&p| p > 0);
    if !valid {
        return equal_edges(count);
    }
    let total: f32 = percents
        .iter()
        .map(|&p| p.max(0) as f32)
        .sum::<f32>()
        .max(PERCENT_SCALE);
    let mut out = vec![0.0f32; count + 1];
    let mut acc = 0.0f32;
    for i in 0..count {
        acc += percents[i].max(0) as f32;
        out[i + 1] = (acc / total).clamp(0.0, 1.0);
    }
    out[count] = 1.0;
    out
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
                                        .map(|n| n as i32)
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
