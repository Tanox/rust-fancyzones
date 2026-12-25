//! 布局分区几何：把 `custom-layouts.json` / `default-layouts.json` 解析为归一化分区矩形
//! （0.0–1.0，相对显示器），供 macOS 窗口吸附后端使用，Linux 后端后续可复用。
//! 纯配置解析，全平台编译；非 macOS 目标暂无调用方（允许 dead_code）。

#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use serde_json::Value;

use crate::backend::ZoneRect;
use crate::json_util::{number, read_array, text};
use crate::layouts::LayoutView;

/// 百分比基准：本体 `rows-percentage` / `columns-percentage` 以 10000 表示 100%。
const PERCENT_SCALE: f32 = 10000.0;

/// 按布局视图解析归一化分区列表。自定义布局按 uuid 回查原始定义；
/// 内置布局（rows/columns/grid/priority-grid/focus）按 `zone_count` 生成。
pub fn zones_for_view(view: &LayoutView) -> Vec<ZoneRect> {
    if view.apply_type == "custom" {
        for node in read_array("custom-layouts.json", "custom-layouts") {
            if text(node.get("uuid")).eq_ignore_ascii_case(&view.uuid) {
                return custom_zones(&node);
            }
        }
        return Vec::new();
    }
    default_zones(&view.apply_type, view.zone_count)
}

fn custom_zones(node: &Value) -> Vec<ZoneRect> {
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

fn grid_zones(info: &Value) -> Vec<ZoneRect> {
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
fn grid_from_map(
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

fn canvas_zones(info: &Value) -> Vec<ZoneRect> {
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

/// 内置布局分区：对齐本体 `LayoutConfigurator` 的 Rows / Columns / Grid / PriorityGrid / Focus。
pub fn default_zones(kind: &str, zone_count: i32) -> Vec<ZoneRect> {
    let count = zone_count.max(1) as usize;
    match kind {
        "rows" => uniform_zones(count, 1),
        "columns" => uniform_zones(1, count),
        "grid" | "priority-grid" => {
            let (rows, cols) = grid_shape(count);
            let mut map = vec![vec![0i32; cols]; rows];
            let mut index = 0i32;
            for row in map.iter_mut() {
                for cell in row.iter_mut() {
                    *cell = index;
                    if index < count as i32 - 1 {
                        index += 1;
                    }
                }
            }
            grid_from_map(rows, cols, &equal_edges(rows), &equal_edges(cols), &map)
        }
        "focus" => focus_zones(count),
        _ => Vec::new(),
    }
}

fn grid_shape(count: usize) -> (usize, usize) {
    let mut rows = 1usize;
    while count / rows >= rows {
        rows += 1;
    }
    rows -= 1;
    if rows == 0 {
        rows = 1;
    }
    let mut cols = count / rows;
    if !count.is_multiple_of(rows) {
        cols += 1;
    }
    (rows, cols.max(1))
}

fn uniform_zones(rows: usize, cols: usize) -> Vec<ZoneRect> {
    let mut zones = Vec::with_capacity(rows * cols);
    let row_edges = equal_edges(rows);
    let col_edges = equal_edges(cols);
    for r in 0..rows {
        for c in 0..cols {
            zones.push(ZoneRect {
                left: col_edges[c],
                top: row_edges[r],
                right: col_edges[c + 1],
                bottom: row_edges[r + 1],
            });
        }
    }
    zones
}

fn focus_zones(count: usize) -> Vec<ZoneRect> {
    if count <= 1 {
        return vec![ZoneRect {
            left: 0.0,
            top: 0.0,
            right: 1.0,
            bottom: 1.0,
        }];
    }
    let mut zones = Vec::with_capacity(count);
    zones.push(ZoneRect {
        left: 0.0,
        top: 0.0,
        right: 0.5,
        bottom: 1.0,
    });
    let side = (count - 1) as f32;
    for i in 0..(count - 1) {
        zones.push(ZoneRect {
            left: 0.5,
            top: i as f32 / side,
            right: 1.0,
            bottom: (i + 1) as f32 / side,
        });
    }
    zones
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

fn equal_edges(count: usize) -> Vec<f32> {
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

/// 在归一化坐标 (nx, ny) 处查找包含该点的最小分区；落在间隙时取中心最近的分区。
pub fn zone_at(zones: &[ZoneRect], nx: f32, ny: f32) -> Option<usize> {
    let mut containing: Option<(usize, f32)> = None;
    let mut nearest: Option<(usize, f32)> = None;
    for (index, zone) in zones.iter().enumerate() {
        let area = ((zone.right - zone.left) * (zone.bottom - zone.top)).abs();
        if nx >= zone.left
            && nx <= zone.right
            && ny >= zone.top
            && ny <= zone.bottom
            && containing.map(|(_, best)| area < best).unwrap_or(true)
        {
            containing = Some((index, area));
        }
        let cx = (zone.left + zone.right) * 0.5;
        let cy = (zone.top + zone.bottom) * 0.5;
        let dist = (nx - cx).powi(2) + (ny - cy).powi(2);
        if nearest.map(|(_, best)| dist < best).unwrap_or(true) {
            nearest = Some((index, dist));
        }
    }
    containing.or(nearest).map(|(index, _)| index)
}

/// 把显示区域内的归一化分区换算为屏幕像素矩形 (x, y, width, height)。
pub fn zone_pixel_rect(
    display_x: i32,
    display_y: i32,
    display_width: i32,
    display_height: i32,
    zone: &ZoneRect,
) -> (f64, f64, f64, f64) {
    let left = zone.left.clamp(0.0, 1.0) as f64;
    let top = zone.top.clamp(0.0, 1.0) as f64;
    let right = zone.right.clamp(0.0, 1.0) as f64;
    let bottom = zone.bottom.clamp(0.0, 1.0) as f64;
    let width = display_width as f64;
    let height = display_height as f64;
    let x = display_x as f64 + left * width;
    let y = display_y as f64 + top * height;
    (
        x,
        y,
        (right - left).max(0.0) * width,
        (bottom - top).max(0.0) * height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn approx(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.001,
            "actual {actual} != expected {expected}"
        );
    }

    #[test]
    fn grid_merges_duplicate_cells_and_uses_percentages() {
        let info = json!({
            "rows": 2,
            "columns": 3,
            "rows-percentage": [3000, 7000],
            "columns-percentage": [2500, 5000, 2500],
            "cell-child-map": [[0, 1, 2], [0, 1, 3]]
        });
        let zones = grid_zones(&info);
        assert_eq!(zones.len(), 4);
        // 分区 0：左列整列 25% 宽
        approx(zones[0].left, 0.0);
        approx(zones[0].right, 0.25);
        approx(zones[0].top, 0.0);
        approx(zones[0].bottom, 1.0);
        // 分区 1：中列整列 50% 宽
        approx(zones[1].left, 0.25);
        approx(zones[1].right, 0.75);
        // 分区 2：右上 30% 高
        approx(zones[2].left, 0.75);
        approx(zones[2].right, 1.0);
        approx(zones[2].top, 0.0);
        approx(zones[2].bottom, 0.3);
        // 分区 3：右下
        approx(zones[3].top, 0.3);
        approx(zones[3].bottom, 1.0);
    }

    #[test]
    fn grid_falls_back_to_equal_split_without_map() {
        let info = json!({ "rows": 2, "columns": 2 });
        let zones = grid_zones(&info);
        assert_eq!(zones.len(), 4);
        approx(zones[0].right, 0.5);
        approx(zones[3].left, 0.5);
        approx(zones[3].top, 0.5);
    }

    #[test]
    fn canvas_scales_by_reference_size() {
        let info = json!({
            "ref-width": 2000,
            "ref-height": 1000,
            "zones": [
                { "X": 0, "Y": 0, "width": 1000, "height": 1000 },
                { "X": 1000, "Y": 250, "width": 1000, "height": 500 }
            ]
        });
        let zones = canvas_zones(&info);
        assert_eq!(zones.len(), 2);
        approx(zones[0].right, 0.5);
        approx(zones[0].bottom, 1.0);
        approx(zones[1].left, 0.5);
        approx(zones[1].top, 0.25);
        approx(zones[1].bottom, 0.75);
    }

    #[test]
    fn default_grid_and_rows() {
        let rows = default_zones("rows", 3);
        assert_eq!(rows.len(), 3);
        approx(rows[1].top, 1.0 / 3.0);
        approx(rows[1].bottom, 2.0 / 3.0);
        approx(rows[0].right, 1.0);

        let cols = default_zones("columns", 4);
        assert_eq!(cols.len(), 4);
        approx(cols[3].left, 0.75);

        let grid = default_zones("grid", 4);
        assert_eq!(grid.len(), 4);
        approx(grid[3].left, 0.5);
        approx(grid[3].top, 0.5);

        let grid3 = default_zones("priority-grid", 3);
        assert_eq!(grid3.len(), 3);
        approx(grid3[0].right, 1.0 / 3.0);
        approx(grid3[2].left, 2.0 / 3.0);
    }

    #[test]
    fn default_focus_has_main_and_side_zones() {
        let zones = default_zones("focus", 3);
        assert_eq!(zones.len(), 3);
        approx(zones[0].right, 0.5);
        approx(zones[0].bottom, 1.0);
        approx(zones[1].left, 0.5);
        approx(zones[1].bottom, 0.5);
        approx(zones[2].top, 0.5);
        approx(zones[2].bottom, 1.0);
    }

    #[test]
    fn zone_at_prefers_containing_smallest_then_nearest() {
        let zones = vec![
            ZoneRect {
                left: 0.0,
                top: 0.0,
                right: 1.0,
                bottom: 1.0,
            },
            ZoneRect {
                left: 0.0,
                top: 0.0,
                right: 0.5,
                bottom: 0.5,
            },
        ];
        assert_eq!(zone_at(&zones, 0.25, 0.25), Some(1));
        assert_eq!(zone_at(&zones, 0.75, 0.75), Some(0));
        // 都没有包含时（缩小大分区模拟间隙）取中心最近
        let gap = vec![
            ZoneRect {
                left: 0.0,
                top: 0.0,
                right: 0.4,
                bottom: 1.0,
            },
            ZoneRect {
                left: 0.6,
                top: 0.0,
                right: 1.0,
                bottom: 1.0,
            },
        ];
        assert_eq!(zone_at(&gap, 0.45, 0.5), Some(0));
        assert_eq!(zone_at(&gap, 0.55, 0.5), Some(1));
        assert_eq!(zone_at(&[], 0.5, 0.5), None);
    }

    #[test]
    fn pixel_rect_maps_to_display_bounds() {
        let zone = ZoneRect {
            left: 0.25,
            top: 0.5,
            right: 0.75,
            bottom: 1.0,
        };
        let (x, y, width, height) = zone_pixel_rect(100, 200, 1000, 800, &zone);
        assert!((x - 350.0).abs() < 0.001);
        assert!((y - 600.0).abs() < 0.001);
        assert!((width - 500.0).abs() < 0.001);
        assert!((height - 400.0).abs() < 0.001);
    }
}
