//! 布局分区几何：把 `custom-layouts.json` / `default-layouts.json` 解析为归一化分区矩形
//! （0.0–1.0，相对显示器），Windows 本体（`fzcore::zones`）与 macOS 窗口吸附后端共用。
//! 纯配置解析，全平台编译；仅 macOS 使用的命中/像素换算在其它平台允许 dead_code。

use crate::backend::ZoneRect;
use crate::json_util::{read_array, text};
use crate::layouts::LayoutView;

mod defaults;
pub(crate) mod grid_spec;
mod parse;
mod priority;
#[cfg(test)]
mod tests;

/// 按布局视图解析归一化分区列表。自定义布局按 uuid 回查原始定义；
/// 内置布局（rows/columns/grid/priority-grid/focus）按 `zone_count` 生成。
pub fn zones_for_view(view: &LayoutView) -> Vec<ZoneRect> {
    if view.apply_type == "custom" {
        for node in read_array("custom-layouts.json", "custom-layouts") {
            if text(node.get("uuid")).eq_ignore_ascii_case(&view.uuid) {
                return parse::custom_zones(&node);
            }
        }
        return Vec::new();
    }
    default_zones(&view.apply_type, view.zone_count)
}

/// 由内存中的网格行列百分比与单元格表生成归一化分区（编辑器拖动网格边线时实时预览）。
// 仅 Windows 布局编辑器（`editor_preview` / `editor_thumbs`）使用，macOS 下无调用方。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn zones_from_grid(
    row_percent: &[i32],
    col_percent: &[i32],
    map: &[Vec<i32>],
) -> Vec<ZoneRect> {
    parse::grid_from_percents(row_percent, col_percent, map)
}

/// 内置布局分区：对齐本体 `LayoutConfigurator` 的 Rows / Columns / Grid / PriorityGrid / Focus。
pub fn default_zones(kind: &str, zone_count: i32) -> Vec<ZoneRect> {
    let count = zone_count.max(1) as usize;
    match kind {
        "rows" => defaults::uniform_zones(count, 1),
        "columns" => defaults::uniform_zones(1, count),
        "grid" => defaults::default_grid_zones(count),
        "priority-grid" => priority::priority_grid_zones(count),
        "focus" => defaults::focus_zones(count),
        _ => Vec::new(),
    }
}

/// 在归一化坐标 (nx, ny) 处查找包含该点的最小分区；落在间隙时取中心最近的分区。
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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
