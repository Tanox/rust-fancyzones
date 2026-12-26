//! 分区像素几何：把匹配到的布局解析为工作区坐标系里的屏幕像素矩形，
//! 应用本体 `LayoutConfigurator` 的间距规则（外缘 spacing、相邻 spacing/2），
//! 并提供光标命中测试（Smallest / Largest / ClosestCenter / Positional）。

use windows::Win32::Foundation::RECT;

use crate::json_util::{read_array, text};
use crate::layouts::LayoutView;
use crate::zone_geometry;

use super::applied::AppliedLayout;
use super::monitor::MonitorGeom;
use super::rect::RectExt;

#[derive(Clone, Debug, PartialEq)]
pub struct PixelZone {
    pub id: usize,
    pub rect: RECT,
}

fn custom_layout_kind(uuid: &str) -> String {
    for node in read_array("custom-layouts.json", "custom-layouts") {
        if text(node.get("uuid")).eq_ignore_ascii_case(uuid) {
            return text(node.get("type")).to_ascii_lowercase();
        }
    }
    String::new()
}

/// canvas 自定义布局与 focus 布局不应用间距（本体只在 Grid/Rows/Columns/PriorityGrid 传 spacing）。
fn spacing_applies(layout: &AppliedLayout, custom_kind: &str) -> bool {
    match layout.layout_type.as_str() {
        "custom" => custom_kind != "canvas",
        "rows" | "columns" | "grid" | "priority-grid" => true,
        _ => false,
    }
}

/// 按设置把归一化分区换算成工作区像素矩形并应用间距。
pub fn zones_for(monitor: &MonitorGeom, layout: &AppliedLayout) -> Vec<PixelZone> {
    let view = LayoutView {
        uuid: layout.uuid.clone(),
        name: String::new(),
        geometry: String::new(),
        applied_count: 0,
        applied_to: String::new(),
        zone_count: layout.zone_count,
        show_spacing: layout.show_spacing,
        spacing: layout.spacing,
        sensitivity_radius: layout.sensitivity_radius,
        apply_type: layout.layout_type.clone(),
    };
    let normalized = zone_geometry::zones_for_view(&view);
    if normalized.is_empty() {
        return Vec::new();
    }
    let kind = if layout.layout_type == "custom" {
        custom_layout_kind(&layout.uuid)
    } else {
        String::new()
    };
    let spacing = if layout.show_spacing && spacing_applies(layout, &kind) {
        layout.spacing.max(0)
    } else {
        0
    };

    let w = monitor.work.width();
    let h = monitor.work.height();
    let mut zones = Vec::with_capacity(normalized.len());
    for (index, zone) in normalized.iter().enumerate() {
        let l = zone.left.clamp(0.0, 1.0);
        let t = zone.top.clamp(0.0, 1.0);
        let r = zone.right.clamp(0.0, 1.0);
        let b = zone.bottom.clamp(0.0, 1.0);
        let mut left = (l * w as f32).round() as i32;
        let mut top = (t * h as f32).round() as i32;
        let mut right = (r * w as f32).round() as i32;
        let mut bottom = (b * h as f32).round() as i32;
        if spacing > 0 {
            let half = spacing / 2;
            left += if l <= 0.0001 { spacing } else { half };
            top += if t <= 0.0001 { spacing } else { half };
            right -= if r >= 0.9999 { spacing } else { half };
            bottom -= if b >= 0.9999 { spacing } else { half };
        }
        if right <= left || bottom <= top {
            return Vec::new();
        }
        zones.push(PixelZone {
            id: index,
            rect: RECT {
                left: monitor.work.left + left,
                top: monitor.work.top + top,
                right: monitor.work.left + right,
                bottom: monitor.work.top + bottom,
            },
        });
    }
    zones
}

#[path = "zones_hit.rs"]
mod zones_hit;
pub use zones_hit::{zone_at, zone_in_direction};

#[cfg(test)]
#[path = "zones_tests.rs"]
mod tests;
