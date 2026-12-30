//! 分区像素几何：把匹配到的布局解析为工作区坐标系里的屏幕像素矩形，
//! 应用本体 `LayoutConfigurator` 的间距规则（外缘 spacing、相邻 spacing/2），
//! 并提供光标命中测试（Smallest / Largest / ClosestCenter / Positional）。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::RECT;

use crate::backend::ZoneRect;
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

/// custom-layouts.json 的 uuid → 类型缓存：拖拽期间不重复读盘，配置重载时失效。
static CUSTOM_KINDS: OnceLock<Mutex<Option<HashMap<String, String>>>> = OnceLock::new();

fn load_custom_kinds() -> HashMap<String, String> {
    let mut map = HashMap::new();
    for node in read_array("custom-layouts.json", "custom-layouts") {
        let uuid = text(node.get("uuid"));
        if !uuid.is_empty() {
            map.insert(
                uuid.to_ascii_lowercase(),
                text(node.get("type")).to_ascii_lowercase(),
            );
        }
    }
    map
}

fn custom_layout_kind(uuid: &str) -> String {
    let cell = CUSTOM_KINDS.get_or_init(|| Mutex::new(None));
    let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(load_custom_kinds());
    }
    guard
        .as_ref()
        .and_then(|map| map.get(&uuid.to_ascii_lowercase()).cloned())
        .unwrap_or_default()
}

/// 配置重载后清空自定义布局类型缓存。
pub fn invalidate_custom_cache() {
    if let Some(cell) = CUSTOM_KINDS.get() {
        *cell.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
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
    zones_for_normalized(monitor, layout, &normalized)
}

/// 由已解析的归一化分区生成工作区像素矩形并应用间距（编辑器拖动网格边线时用内存态比例实时预览）。
pub fn zones_for_normalized(
    monitor: &MonitorGeom,
    layout: &AppliedLayout,
    normalized: &[ZoneRect],
) -> Vec<PixelZone> {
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
    for zone in normalized.iter() {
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
        // 跳过退化分区（不让单个坏分区导致整个显示器没有分区）
        if right <= left || bottom <= top {
            continue;
        }
        let id = zones.len();
        zones.push(PixelZone {
            id,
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

#[path = "zones_algo.rs"]
mod zones_algo;
#[path = "zones_hit.rs"]
mod zones_hit;
pub use zones_hit::{combined_zone_range, zone_at, zones_at};

#[cfg(test)]
#[path = "zones_tests.rs"]
mod tests;
