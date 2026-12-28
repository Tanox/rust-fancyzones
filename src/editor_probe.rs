//! 编辑器自动化探针（`FancyZonesEditor.exe --probe`）：隔离配置下校验
//! 读取自定义布局 → 预览缩放绘制像素 → 保存写回（保留未知字段、同步已套用条目）→ 本体热加载。
//! 由 `scripts\probe-t39.ps1` 断言输出。

#[path = "fzcore/probe_canvas.rs"]
mod canvas;

use std::fs;
use std::path::Path;

use windows::Win32::Foundation::RECT;

use crate::fzcore::applied::AppliedLayout;
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::overlay_render::{rgb, ZoneStyle, KEY_COLOR};
use crate::fzcore::state;
use crate::fzcore::watch::Watcher;
use crate::fzcore::zones::{self, PixelZone};
use crate::json_util::{read_array, text};
use crate::monitors::Monitor;
use crate::platform;
use crate::store;

use super::data::{self, EditorLayout};
use super::params::TargetMonitor;
use super::preview;

struct ProbeResult {
    name: &'static str,
    ok: bool,
    detail: String,
}

fn result(name: &'static str, ok: bool, detail: String) -> ProbeResult {
    ProbeResult { name, ok, detail }
}

fn probe_target() -> TargetMonitor {
    TargetMonitor {
        label: "PROBE".to_string(),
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

fn synthetic_monitor() -> MonitorGeom {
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

fn check_pixels(layout: &EditorLayout, target: &TargetMonitor, zones: &[PixelZone]) -> ProbeResult {
    let name = "编辑器预览分区绘制";
    let Some(canvas) = canvas::Canvas::new(320, 240) else {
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

fn find_node<'a>(dir: &Path, uuid: &str) -> Option<serde_json::Value> {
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

fn check_saved(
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
    let ok = after.name == new_name
        && after.spacing == new_spacing
        && info_kept
        && bak_ok
        && applied_ok;
    result(
        name,
        ok,
        format!(
            "名称={} 间距={} 未知字段保留={info_kept} 备份一致={bak_ok} 已套用条目={applied_count}（间距同步={applied_ok}）",
            after.name, after.spacing
        ),
    )
}

fn check_reload(watcher: &mut Watcher, chosen: &EditorLayout, new_spacing: i32) -> ProbeResult {
    let name = "编辑器保存触发本体热加载";
    let first_poll = watcher.poll();
    let entry = state::with(|s| {
        s.applied
            .iter()
            .find(|entry| entry.layout.uuid.eq_ignore_ascii_case(&chosen.uuid))
            .cloned()
    });
    let Some(entry) = entry else {
        return result(name, false, "重载后没有匹配的已套用条目".to_string());
    };
    let spacing_ok = entry.layout.spacing == new_spacing;
    let zones = zones::zones_for(&synthetic_monitor(), &entry.layout);
    let edge_ok = zones
        .first()
        .map(|zone| zone.rect.left == new_spacing)
        .unwrap_or(false);
    let second_poll = watcher.poll();
    let ok = first_poll && spacing_ok && edge_ok && !second_poll;
    result(
        name,
        ok,
        format!(
            "首次轮询={first_poll} 重载间距={} 期望={new_spacing} 首分区外缘={} 二次轮询={second_poll}",
            entry.layout.spacing,
            zones.first().map(|z| z.rect.left).unwrap_or(-1)
        ),
    )
}

fn pick_applied_layout(layouts: &[EditorLayout]) -> Option<EditorLayout> {
    let applied = read_array("applied-layouts.json", "applied-layouts");
    for node in applied {
        let uuid = text(node.get("applied-layout").and_then(|a| a.get("uuid")));
        if let Some(found) = layouts.iter().find(|l| l.uuid.eq_ignore_ascii_case(&uuid)) {
            return Some(found.clone());
        }
    }
    None
}

pub(crate) fn run() -> usize {
    let mut results = Vec::new();
    let dir = store::config_dir();
    let (layouts, target) = (data::load_layouts_in(&dir), probe_target());
    match layouts {
        Ok(list) if !list.is_empty() => {
            let first = list[0].clone();
            let zones = preview::preview_zones(&first, &target);
            let ok = !first.uuid.is_empty() && !first.name.is_empty() && zones.len() == 4;
            results.push(result(
                "编辑器读取自定义布局",
                ok,
                format!("{} 个布局，首个 {} 共 {} 区", list.len(), first.name, zones.len()),
            ));
            results.push(check_pixels(&first, &target, &zones));

            let chosen = pick_applied_layout(&list).unwrap_or(first);
            let new_spacing = if chosen.spacing < 100 {
                chosen.spacing + 7
            } else {
                chosen.spacing - 7
            };
            let new_name = format!("{}·探针", chosen.name);
            let old_raw =
                fs::read_to_string(data::layouts_file_in(&dir)).unwrap_or_default();
            let mut watcher = Watcher::new();
            let saved = match data::save_edit_in(&dir, &chosen.uuid, &new_name, new_spacing) {
                Ok(()) => check_saved(&dir, &chosen, &new_name, new_spacing, &old_raw),
                Err(err) => result("编辑器保存写回保留未知字段", false, err),
            };
            results.push(saved);
            results.push(check_reload(&mut watcher, &chosen, new_spacing));
        }
        Ok(_) => results.push(result(
            "编辑器读取自定义布局",
            false,
            "隔离配置里没有自定义布局".to_string(),
        )),
        Err(err) => results.push(result("编辑器读取自定义布局", false, err)),
    }

    let failed = results.iter().filter(|item| !item.ok).count();
    for item in &results {
        platform::out(&format!(
            "PROBE {} {}: {}\n",
            if item.ok { "PASS" } else { "FAIL" },
            item.name,
            item.detail
        ));
    }
    platform::out(&format!(
        "PROBE SUMMARY: {} passed, {} failed\n",
        results.len() - failed,
        failed
    ));
    failed
}
