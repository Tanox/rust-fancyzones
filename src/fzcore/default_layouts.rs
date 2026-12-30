//! 默认布局回退（对齐上游 `DefaultLayouts` 与 `AppliedLayouts::ApplyDefaultLayout`）：
//! 显示器没有已套用布局时，按显示器方向（水平 / 垂直）取 `default-layouts.json` 中的默认布局；
//! 文件缺失、解析失败或缺少该方向条目时回退内置默认（水平 `priority-grid` 3 区、垂直 `rows` 3 区）。

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

use crate::json_util::{flag, number, read_array_checked, text};

use super::applied::AppliedLayout;
use super::monitor::MonitorGeom;

const NULL_UUID: &str = "{00000000-0000-0000-0000-000000000000}";

type Defaults = (Option<AppliedLayout>, Option<AppliedLayout>);

static CACHE: OnceLock<Mutex<Option<Defaults>>> = OnceLock::new();

/// 内置默认：水平用 `AppliedLayout::default()`（`priority-grid` 3 区），垂直改 `rows`。
fn builtin(vertical: bool) -> AppliedLayout {
    let mut layout = AppliedLayout::default();
    if vertical {
        layout.layout_type = "rows".to_string();
    }
    layout
}

/// 该显示器是否竖屏（上游按完整显示器矩形宽高判定，高 > 宽即垂直配置）。
pub(super) fn is_vertical(width: i32, height: i32) -> bool {
    height > width
}

fn parse_layout(node: &Value) -> Option<AppliedLayout> {
    let layout = node.get("layout")?;
    let kind = text(layout.get("type"));
    if kind.is_empty() {
        return None;
    }
    let uuid = text(layout.get("uuid"));
    Some(AppliedLayout {
        uuid: if uuid.is_empty() {
            NULL_UUID.to_string()
        } else {
            uuid
        },
        layout_type: kind,
        show_spacing: flag(layout.get("show-spacing"), true),
        spacing: number(layout.get("spacing"), 16),
        zone_count: number(layout.get("zone-count"), 3).max(1),
        sensitivity_radius: number(layout.get("sensitivity-radius"), 20).max(0),
    })
}

/// 解析 `default-layouts.json` 条目为（水平默认、垂直默认）；同类条目以后者为准（对齐上游 map 覆盖）。
pub(super) fn parse_defaults(items: &[Value]) -> Defaults {
    let (mut horizontal, mut vertical) = (None, None);
    for node in items {
        let Some(layout) = parse_layout(node) else {
            continue;
        };
        match text(node.get("monitor-configuration-type")).as_str() {
            "horizontal" => horizontal = Some(layout),
            "vertical" => vertical = Some(layout),
            _ => {}
        }
    }
    (horizontal, vertical)
}

fn cache() -> &'static Mutex<Option<Defaults>> {
    CACHE.get_or_init(|| Mutex::new(None))
}

/// 配置重载时丢掉解析缓存，下次查询重新读取 `default-layouts.json`。
pub fn invalidate() {
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// 读缓存；解析失败（半截写入 / 坏 JSON）时**不写缓存**并返回空默认，
/// 使下一次查询或配置重载能自动重试，而不是把空默认缓存到下次 `invalidate()`。
fn load() -> Defaults {
    load_with(|| read_array_checked("default-layouts.json", "default-layouts"))
}

fn load_with(read: impl FnOnce() -> Option<Vec<Value>>) -> Defaults {
    let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(cached) = guard.clone() {
        return cached;
    }
    let Some(items) = read() else {
        return (None, None);
    };
    let parsed = parse_defaults(&items);
    *guard = Some(parsed.clone());
    parsed
}

/// 未套用任何布局时的默认布局：按显示器方向取 `default-layouts.json`，缺失回退内置默认。
pub fn for_monitor(monitor: &MonitorGeom) -> AppliedLayout {
    let (horizontal, vertical) = load();
    let is_vertical = is_vertical(monitor.monitor.width, monitor.monitor.height);
    let picked = if is_vertical { vertical } else { horizontal };
    picked.unwrap_or_else(|| builtin(is_vertical))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn orientation_uses_monitor_dimensions() {
        assert!(is_vertical(1080, 1920));
        assert!(!is_vertical(1920, 1080));
        assert!(!is_vertical(1080, 1080));
    }

    #[test]
    fn builtin_defaults_follow_orientation() {
        let horizontal = builtin(false);
        assert_eq!(horizontal.layout_type, "priority-grid");
        assert_eq!(horizontal.zone_count, 3);
        assert_eq!(horizontal.uuid, NULL_UUID);
        let vertical = builtin(true);
        assert_eq!(vertical.layout_type, "rows");
        assert_eq!(vertical.zone_count, 3);
    }

    #[test]
    fn parse_reads_both_orientations_and_last_entry_wins() {
        let items = vec![
            json!({
                "monitor-configuration-type": "horizontal",
                "layout": { "uuid": "h1", "type": "focus", "zone-count": 5, "spacing": 8 }
            }),
            json!({
                "monitor-configuration-type": "vertical",
                "layout": { "uuid": "v1", "type": "columns" }
            }),
            json!({
                "monitor-configuration-type": "horizontal",
                "layout": { "uuid": "h2", "type": "grid", "zone-count": 4, "show-spacing": false }
            }),
            json!({ "monitor-configuration-type": "horizontal", "layout": { "type": "" } }),
            json!({ "monitor-configuration-type": "sideways", "layout": { "type": "rows" } }),
        ];
        let (horizontal, vertical) = parse_defaults(&items);
        let horizontal = horizontal.expect("水平默认");
        assert_eq!(horizontal.uuid, "h2");
        assert_eq!(horizontal.layout_type, "grid");
        assert_eq!(horizontal.zone_count, 4);
        assert!(!horizontal.show_spacing);
        assert_eq!(horizontal.sensitivity_radius, 20);
        let vertical = vertical.expect("垂直默认");
        assert_eq!(vertical.uuid, "v1");
        assert_eq!(vertical.layout_type, "columns");
        // 空 uuid 归一为 NULL_GUID
        assert_eq!(vertical.zone_count, 3);
    }

    #[test]
    fn missing_uuid_falls_back_to_null_guid() {
        let items = vec![json!({
            "monitor-configuration-type": "vertical",
            "layout": { "type": "rows" }
        })];
        let (_, vertical) = parse_defaults(&items);
        assert_eq!(vertical.expect("垂直默认").uuid, NULL_UUID);
    }

    #[test]
    fn parse_failure_is_not_cached_so_next_query_retries() {
        invalidate();
        // 解析失败：返回空默认，且不把空结果写进缓存
        let failed = load_with(|| None);
        assert!(failed.0.is_none() && failed.1.is_none());
        assert!(cache().lock().unwrap_or_else(|e| e.into_inner()).is_none());
        // 文件修好后下一次查询能读到内容
        let retried = load_with(|| {
            Some(vec![json!({
                "monitor-configuration-type": "horizontal",
                "layout": { "uuid": "retry", "type": "grid" }
            })])
        });
        assert_eq!(retried.0.expect("重试后读到水平默认").uuid, "retry");
        // 成功后命中缓存，不再读盘
        let cached = load_with(|| panic!("命中缓存时不应再次读取默认布局"));
        assert_eq!(cached.0.expect("缓存命中").uuid, "retry");
        invalidate();
    }
}
