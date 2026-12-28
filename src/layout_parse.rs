//! 把 custom-layouts.json / default-layouts.json 解析成界面与写入用的 LayoutView。

use serde_json::Value;

use crate::ids::NULL_GUID;
use crate::json_util::{flag, number, read_array, text, value_text};
use crate::layouts::LayoutView;

pub fn applied_labels() -> Vec<(String, Vec<String>)> {
    let mut map: Vec<(String, Vec<String>)> = Vec::new();
    for node in read_array("applied-layouts.json", "applied-layouts") {
        let uuid = text(node.get("applied-layout").and_then(|a| a.get("uuid")));
        if uuid.is_empty() {
            continue;
        }
        let device = node.get("device");
        let monitor = device
            .and_then(|d| d.get("monitor"))
            .map(value_text)
            .unwrap_or_else(|| "?".into());
        let num = device
            .and_then(|d| d.get("monitor-number"))
            .map(value_text)
            .unwrap_or_else(|| "?".into());
        let label = format!("{monitor} #{num}");
        match map.iter_mut().find(|(u, _)| u.eq_ignore_ascii_case(&uuid)) {
            Some((_, list)) => {
                if !list.contains(&label) {
                    list.push(label);
                }
            }
            None => map.push((uuid, vec![label])),
        }
    }
    map
}

pub fn custom_views(applied: &[(String, Vec<String>)]) -> Vec<LayoutView> {
    read_array("custom-layouts.json", "custom-layouts")
        .iter()
        .map(|node| {
            let uuid = text(node.get("uuid"));
            let raw_name = match text(node.get("name")) {
                n if n.is_empty() => "(未命名)".to_string(),
                n => n,
            };
            let kind = match text(node.get("type")) {
                t if t.is_empty() => "?".to_string(),
                t => t,
            };
            let info = node.get("info");
            let pick = |key: &str| info.and_then(|i| i.get(key));
            let (geometry, zone_count) = match kind.as_str() {
                "grid" => {
                    let rows = number(pick("rows"), -1);
                    let cols = number(pick("columns"), -1);
                    let geometry = format!("{} 行 × {} 列", display_num(rows), display_num(cols));
                    (geometry, grid_zone_count(pick("cell-child-map")))
                }
                "canvas" => {
                    let count = pick("zones")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len() as i32)
                        .unwrap_or(0);
                    ("自由画布".to_string(), count)
                }
                other => (other.to_string(), 0),
            };
            let (applied_count, applied_to) = applied_for(applied, &uuid);
            LayoutView {
                uuid,
                name: format!("{raw_name}（自定义）"),
                geometry,
                applied_count,
                applied_to,
                zone_count,
                show_spacing: flag(pick("show-spacing"), true),
                spacing: number(pick("spacing"), 16),
                sensitivity_radius: number(pick("sensitivity-radius"), 20),
                apply_type: "custom".to_string(),
            }
        })
        .collect()
}

pub fn default_views(applied: &[(String, Vec<String>)]) -> Vec<LayoutView> {
    read_array("default-layouts.json", "default-layouts")
        .iter()
        .filter_map(|node| {
            let layout = node.get("layout")?;
            let kind = text(layout.get("type"));
            let mut uuid = text(layout.get("uuid"));
            if uuid.is_empty() {
                uuid = NULL_GUID.to_string();
            }
            let geometry = match kind.as_str() {
                "priority-grid" => "优先网格（内置）".to_string(),
                "grid" => "网格（内置）".to_string(),
                "rows" => "行（内置）".to_string(),
                "columns" => "列（内置）".to_string(),
                "focus" => "专注（1 主 + N 副）".to_string(),
                other => other.to_string(),
            };
            let (applied_count, applied_to) = applied_for(applied, &uuid);
            Some(LayoutView {
                uuid,
                name: format!("内置布局 {}（内置）", kind),
                geometry,
                applied_count,
                applied_to,
                zone_count: number(layout.get("zone-count"), 3),
                show_spacing: flag(layout.get("show-spacing"), true),
                spacing: number(layout.get("spacing"), 16),
                sensitivity_radius: number(layout.get("sensitivity-radius"), 20),
                apply_type: kind,
            })
        })
        .collect()
}

/// 对应 `GridLayoutInfo::zoneCount()`：取 cell-child-map 最大值 + 1（空表按 1 处理）。
fn grid_zone_count(map: Option<&Value>) -> i32 {
    let mut high = 0i32;
    if let Some(rows) = map.and_then(|v| v.as_array()) {
        for row in rows {
            if let Some(cells) = row.as_array() {
                for cell in cells {
                    if let Some(value) = cell.as_i64() {
                        let parsed = i32::try_from(value).unwrap_or(i32::MAX - 1);
                        high = high.max(parsed);
                    }
                }
            }
        }
    }
    high.saturating_add(1)
}

fn applied_for(applied: &[(String, Vec<String>)], uuid: &str) -> (usize, String) {
    match applied.iter().find(|(u, _)| u.eq_ignore_ascii_case(uuid)) {
        Some((_, list)) if !list.is_empty() => (list.len(), list.join("、")),
        _ => (0, "—".to_string()),
    }
}

fn display_num(value: i32) -> String {
    if value < 0 {
        "?".to_string()
    } else {
        value.to_string()
    }
}
