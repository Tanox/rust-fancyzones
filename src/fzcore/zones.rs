//! 分区像素几何：把匹配到的布局解析为工作区坐标系里的屏幕像素矩形，
//! 应用本体 `LayoutConfigurator` 的间距规则（外缘 spacing、相邻 spacing/2），
//! 并提供光标命中测试（Smallest / Largest / ClosestCenter / Positional）。

use windows::Win32::Foundation::{POINT, RECT};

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

fn area(rect: &RECT) -> i64 {
    let w = (rect.right - rect.left).max(0) as i64;
    let h = (rect.bottom - rect.top).max(0) as i64;
    w * h
}

fn center_distance(rect: &RECT, pt: POINT) -> i64 {
    let cx = (rect.left + rect.right) / 2;
    let cy = (rect.top + rect.bottom) / 2;
    let dx = (pt.x - cx) as i64;
    let dy = (pt.y - cy) as i64;
    dx * dx + dy * dy
}

fn inside(rect: &RECT, pt: POINT, expand: i32) -> bool {
    pt.x >= rect.left - expand
        && pt.x <= rect.right + expand
        && pt.y >= rect.top - expand
        && pt.y <= rect.bottom + expand
}

/// 光标在屏幕坐标 `pt` 命中哪个分区。
/// `algorithm`：0=最小面积、1=最大面积、2=按位置（返回包含点的最小分区）、3=最近中心。
pub fn zone_at(
    zones: &[PixelZone],
    pt: POINT,
    sensitivity_radius: i32,
    algorithm: i32,
) -> Option<usize> {
    if zones.is_empty() {
        return None;
    }
    let radius = sensitivity_radius.max(0);
    let mut captured: Vec<usize> = Vec::new();
    for (i, zone) in zones.iter().enumerate() {
        if inside(&zone.rect, pt, radius / 2) {
            captured.push(i);
        }
    }
    if captured.is_empty() {
        return None;
    }
    let pick = |cmp: &dyn Fn(&PixelZone, &PixelZone) -> bool| -> usize {
        let mut chosen = captured[0];
        for &idx in captured.iter().skip(1) {
            let (a, b) = (&zones[idx], &zones[chosen]);
            if cmp(a, b) {
                chosen = idx;
            }
        }
        chosen
    };
    let chosen = match algorithm {
        1 => pick(&|a, b| area(&a.rect) > area(&b.rect)),
        3 => pick(&|a, b| center_distance(&a.rect, pt) < center_distance(&b.rect, pt)),
        // Smallest / Positional：优先包含点的最小分区
        0 | 2 => pick(&|a, b| {
            let a_in = inside(&a.rect, pt, 0);
            let b_in = inside(&b.rect, pt, 0);
            match (a_in, b_in) {
                (true, false) => true,
                (false, true) => false,
                _ => area(&a.rect) < area(&b.rect),
            }
        }),
        _ => pick(&|a, b| area(&a.rect) < area(&b.rect)),
    };
    Some(zones[chosen].id)
}

/// 键盘吸附：在 `dir`（VK_LEFT/RIGHT/UP/DOWN）方向上找下一个分区。
/// `anchor` 为当前窗口矩形（未吸附时）或当前分区矩形。
pub fn zone_in_direction(
    zones: &[PixelZone],
    anchor: &RECT,
    current_zone: Option<usize>,
    vk: u32,
) -> Option<usize> {
    let ax = (anchor.left + anchor.right) / 2;
    let ay = (anchor.top + anchor.bottom) / 2;
    let horizontal = vk == 0x25 || vk == 0x27; // LEFT / RIGHT
                                               // 若当前分区与窗口中心重合，则用分区中心连线找相邻分区，避免原地打转
    let current = current_zone.and_then(|id| zones.iter().find(|z| z.id == id));
    let (ox, oy) = match current {
        Some(z) => (
            (z.rect.left + z.rect.right) / 2,
            (z.rect.top + z.rect.bottom) / 2,
        ),
        None => (ax, ay),
    };
    let mut best: Option<(usize, i64, i64)> = None;
    for zone in zones {
        if Some(zone.id) == current_zone {
            continue;
        }
        let cx = (zone.rect.left + zone.rect.right) / 2;
        let cy = (zone.rect.top + zone.rect.bottom) / 2;
        let (primary, secondary) = if horizontal {
            (cx - ox, (cy - oy).abs())
        } else {
            (cy - oy, (cx - ox).abs())
        };
        let in_dir = match vk {
            0x25 | 0x26 => primary < 0, // LEFT / UP
            0x27 | 0x28 => primary > 0, // RIGHT / DOWN
            _ => false,
        };
        if !in_dir {
            continue;
        }
        let key = (primary.abs() as i64, secondary as i64);
        if best
            .map(|(_, p, s)| (key.0, key.1) < (p, s))
            .unwrap_or(true)
        {
            best = Some((zone.id, key.0, key.1));
        }
    }
    best.map(|(id, _, _)| id)
}

#[cfg(test)]
#[path = "zones_tests.rs"]
mod tests;
