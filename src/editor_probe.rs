//! 编辑器自动化探针（`rust-fancyzones.exe --editor --probe`）：隔离配置下校验
//! 读取自定义布局 → 预览缩放绘制像素 → 保存写回（保留未知字段、同步已套用条目）→ 本体热加载
//! → 新增/删除布局 → 网格单元格 / 画布分区 / 默认布局写回。
//! 校验子步骤见 `editor_probe_checks.rs` 与 `editor_probe_edits.rs`；由 `scripts\probe-t39.ps1` 断言输出。

#[path = "editor_probe_cards.rs"]
mod cards;
#[path = "editor_probe_checks.rs"]
mod checks;
#[path = "editor_probe_edits.rs"]
mod edits;

use std::fs;
use std::path::Path;

use crate::fzcore::state;
use crate::fzcore::watch::Watcher;
use crate::fzcore::zones;
use crate::json_util::{read_array, text};
use crate::platform;
use crate::store;

use super::data::{self, EditorLayout};
use super::preview;
use checks::{check_pixels, check_saved, probe_target, synthetic_monitor};

struct ProbeResult {
    name: &'static str,
    ok: bool,
    detail: String,
}

fn result(name: &'static str, ok: bool, detail: String) -> ProbeResult {
    ProbeResult { name, ok, detail }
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

/// 在隔离子目录里校验新增（文件缺失自动初始化 2×2 网格）与删除（回到空列表）闭环。
fn check_add_delete(dir: &Path) -> ProbeResult {
    let name = "编辑器新增与删除布局";
    let sub = dir.join("ops-check");
    if let Err(err) = fs::create_dir_all(&sub) {
        return result(name, false, err.to_string());
    }
    let added = match data::add_layout_in(&sub, "ProbeAdded") {
        Ok(layout) => layout,
        Err(err) => {
            let _ = fs::remove_dir_all(&sub);
            return result(name, false, err);
        }
    };
    let list = data::load_layouts_in(&sub).unwrap_or_default();
    let present = list.len() == 1
        && list[0].uuid.eq_ignore_ascii_case(&added.uuid)
        && list[0].name == "ProbeAdded"
        && list[0].kind == "grid";
    let removed = data::delete_layout_in(&sub, &added.uuid);
    let left = data::load_layouts_in(&sub).unwrap_or_default();
    let _ = fs::remove_dir_all(&sub);
    let ok = present && removed.is_ok() && left.is_empty();
    result(
        name,
        ok,
        format!(
            "新建后布局数={}（名称/类型匹配={present}） 删除结果={} 删除后布局数={}",
            list.len(),
            removed.is_ok(),
            left.len()
        ),
    )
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
                format!(
                    "{} 个布局，首个 {} 共 {} 区",
                    list.len(),
                    first.name,
                    zones.len()
                ),
            ));
            results.push(check_pixels(&target, &zones));

            let chosen = pick_applied_layout(&list).unwrap_or(first);
            let new_spacing = if chosen.spacing < 100 {
                chosen.spacing + 7
            } else {
                chosen.spacing - 7
            };
            let new_name = format!("{}·探针", chosen.name);
            let old_raw = fs::read_to_string(data::layouts_file_in(&dir)).unwrap_or_default();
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
    results.push(check_add_delete(&dir));
    results.push(cards::check(&dir));
    results.push(edits::check_edits(&dir));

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
