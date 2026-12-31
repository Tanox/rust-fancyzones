//! 自定义布局（grid / canvas）解析为归一化分区矩形：入口与 canvas 解析。

use serde_json::Value;

use crate::backend::ZoneRect;
use crate::json_util::{number, text};

#[path = "parse_grid.rs"]
mod parse_grid;
pub(super) use parse_grid::{equal_edges, grid_from_map, grid_zones};

/// 由内存中的网格行列百分比与单元格表生成归一化分区（编辑器实时预览用）。
// 仅 Windows 布局编辑器（`editor_preview` / `editor_thumbs`）使用，macOS 下无调用方。
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn grid_from_percents(
    row_percent: &[i32],
    col_percent: &[i32],
    map: &[Vec<i32>],
) -> Vec<ZoneRect> {
    let rows = map.len();
    let cols = map.first().map(|row| row.len()).unwrap_or(0);
    if rows == 0 || cols == 0 {
        return Vec::new();
    }
    let row_edges = parse_grid::edges(row_percent, rows);
    let col_edges = parse_grid::edges(col_percent, cols);
    parse_grid::grid_from_map(rows, cols, &row_edges, &col_edges, map)
}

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
        .filter_map(|(x, y, width, height)| {
            let left = (x / ref_w).clamp(0.0, 1.0);
            let top = (y / ref_h).clamp(0.0, 1.0);
            let right = ((x + width) / ref_w).clamp(0.0, 1.0);
            let bottom = ((y + height) / ref_h).clamp(0.0, 1.0);
            // 越界/退化分区直接跳过，不让单个坏分区拖垮整个布局
            (right > left && bottom > top).then_some(ZoneRect {
                left,
                top,
                right,
                bottom,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
