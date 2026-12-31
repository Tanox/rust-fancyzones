//! 编辑器探针的校验子步骤：读取布局、预览像素、保存写回与字段保留检查。
//! 由 `editor_probe.rs` 的 `run()` 调用。

use std::fs;
use std::path::Path;

use windows::Win32::Foundation::RECT;

use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::overlay_render::{rgb, ZoneStyle, KEY_COLOR};
use crate::fzcore::probe_canvas::Canvas;
use crate::fzcore::zones::PixelZone;
use crate::json_util::text;
use crate::monitors::Monitor;
use crate::store;

use super::super::params::TargetMonitor;
use super::data::{self, EditorLayout};
use super::preview;
use super::{result, ProbeResult};

pub(super) fn probe_target() -> TargetMonitor {
    TargetMonitor {
        label: "PROBE".to_string(),
        name: "PROBE".to_string(),
        number: 0,
        work_w: 1920,
        work_h: 1080,
    }
}

fn probe_style() -> ZoneStyle {
    ZoneStyle {
        zone_color: rgb((0, 140, 255)),
        border_color: rgb((255, 255, 255)),
        highlight_color: rgb((255, 200, 0)),
        number_color: rgb((0, 0, 0)),
        show_number: false,
        dpi: 96,
    }
}

pub(super) fn synthetic_monitor() -> MonitorGeom {
    MonitorGeom {
        handle: 0,
        monitor: Monitor {
            monitor: "PROBE".to_string(),
            instance: String::new(),
            number: 0,
            serial: String::new(),
            virtual_desktop: String::new(),
            device_name: "PROBE".to_string(),
            width: 1920,
            height: 1080,
            primary: true,
        },
        work: RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        },
        dpi: 96,
    }
}

pub(super) fn check_pixels(target: &TargetMonitor, zones: &[PixelZone]) -> ProbeResult {
    let name = "编辑器预览分区绘制";
    let Some(canvas) = Canvas::new(320, 240) else {
        return result(name, false, "创建离屏画布失败".to_string());
    };
    canvas.fill_key_color();
    let bounds = RECT {
        left: 0,
        top: 0,
        right: 320,
        bottom: 240,
    };
    let work = preview::work_rect_in(bounds, target.work_w, target.work_h);
    let rects = preview::scaled(zones, work, target.work_w, target.work_h);
    let style = probe_style();
    canvas.paint(&rects, &[], &style);
    let Some(first) = rects.first() else {
        return result(name, false, "分区列表为空".to_string());
    };
    let cx = (first.left + first.right) / 2;
    let cy = (first.top + first.bottom) / 2;
    let center = canvas.pixel(cx, cy).unwrap_or(0);
    let corner = canvas.pixel(2, 2).unwrap_or(0);
    let inside = first.left >= work.left && first.bottom <= work.bottom;
    let ok = center == style.zone_color.0 && corner == KEY_COLOR.0 && inside;
    result(
        name,
        ok,
        format!(
            "分区中心={center:#010x} 期望={:#010x}，留白={corner:#010x} 期望={:#010x}，留白比例={}×{}",
            style.zone_color.0,
            KEY_COLOR.0,
            work.right - work.left,
            work.bottom - work.top
        ),
    )
}

fn find_node(dir: &Path, uuid: &str) -> Option<serde_json::Value> {
    let raw = fs::read_to_string(dir.join("custom-layouts.json")).ok()?;
    let root: serde_json::Value = serde_json::from_str(&raw).ok()?;
    root.get("custom-layouts")?
        .as_array()?
        .iter()
        .find(|node| text(node.get("uuid")).eq_ignore_ascii_case(uuid))
        .cloned()
}

fn applied_matches(dir: &Path, uuid: &str, spacing: i32) -> (usize, bool) {
    let raw = match fs::read_to_string(dir.join("applied-layouts.json")) {
        Ok(text) => text,
        Err(_) => return (0, false),
    };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return (0, false);
    };
    let mut count = 0usize;
    let mut all_ok = true;
    if let Some(items) = root.get("applied-layouts").and_then(|v| v.as_array()) {
        for node in items {
            let Some(applied) = node.get("applied-layout") else {
                continue;
            };
            if text(applied.get("uuid")).eq_ignore_ascii_case(uuid) {
                count += 1;
                let value = applied.get("spacing").and_then(|v| v.as_i64());
                if value != Some(i64::from(spacing)) {
                    all_ok = false;
                }
            }
        }
    }
    (count, count > 0 && all_ok)
}

pub(super) fn check_saved(
    dir: &Path,
    chosen: &EditorLayout,
    new_name: &str,
    new_spacing: i32,
    old_raw: &str,
) -> ProbeResult {
    let name = "编辑器保存写回保留未知字段";
    let Ok(list) = data::load_layouts_in(dir) else {
        return result(name, false, "保存后重新读取失败".to_string());
    };
    let Some(after) = list
        .iter()
        .find(|l| l.uuid.eq_ignore_ascii_case(&chosen.uuid))
    else {
        return result(name, false, "保存后找不到该布局".to_string());
    };
    let info_kept = find_node(dir, &chosen.uuid)
        .map(|node| {
            let info = node.get("info");
            let map_ok = info
                .and_then(|i| i.get("cell-child-map"))
                .map(|v| v.is_array())
                .unwrap_or(false);
            let canvas_ok = info
                .and_then(|i| i.get("zones"))
                .map(|v| v.is_array())
                .unwrap_or(false);
            map_ok || canvas_ok
        })
        .unwrap_or(false);
    let bak = store::backup_path(&data::layouts_file_in(dir));
    let bak_ok = fs::read_to_string(&bak)
        .map(|text| text == old_raw)
        .unwrap_or(false);
    let (applied_count, applied_ok) = applied_matches(dir, &chosen.uuid, new_spacing);
    let ok =
        after.name == new_name && after.spacing == new_spacing && info_kept && bak_ok && applied_ok;
    result(
        name,
        ok,
        format!(
            "名称={} 间距={} 未知字段保留={info_kept} 备份一致={bak_ok} 已套用条目={applied_count}（间距同步={applied_ok}）",
            after.name, after.spacing
        ),
    )
}
