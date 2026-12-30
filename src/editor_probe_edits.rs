//! 编辑器探针的编辑写回校验：网格单元格合并写回、画布分区写回与默认布局写回，
//! 均在探针自己的隔离子目录里进行（不触碰真实配置）。

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::json_util::text;

use super::super::{canvas, data, grid};
use super::{result, ProbeResult};

const GRID_UUID: &str = "{11111111-2222-3333-4444-555555555555}";
const CANVAS_UUID: &str = "{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}";
const CHECK_NAME: &str = "编辑器布局编辑写回（网格/画布/默认）";

fn fixture() -> String {
    format!(
        r#"{{
      "custom-layouts": [
        {{
          "uuid": "{GRID_UUID}",
          "name": "ProbeGrid",
          "type": "grid",
          "extra-node": {{ "keep": true }},
          "info": {{
            "rows": 2,
            "columns": 2,
            "rows-percentage": [5000, 5000],
            "columns-percentage": [5000, 5000],
            "cell-child-map": [[0, 1], [2, 3]],
            "show-spacing": false,
            "spacing": 24,
            "sensitivity-radius": 20,
            "unknown-info": "keep"
          }}
        }},
        {{
          "uuid": "{CANVAS_UUID}",
          "name": "ProbeCanvas",
          "type": "canvas",
          "info": {{
            "ref-width": 1920,
            "ref-height": 1080,
            "zones": [{{ "X": 0, "Y": 0, "width": 960, "height": 1080 }}],
            "unknown-info": "keep"
          }}
        }}
      ]
    }}"#
    )
}

fn read_json(dir: &Path, name: &str) -> Option<Value> {
    let raw = fs::read_to_string(dir.join(name)).ok()?;
    serde_json::from_str(&raw).ok()
}

/// 网格：合并首行两格并写回 `info.cell-child-map`，再写回行/列百分比；
/// 重新读取一致且未知字段保留。
fn check_grid(sub: &Path) -> bool {
    let Ok(list) = data::load_layouts_in(sub) else {
        return false;
    };
    let Some(info) = list
        .iter()
        .find(|l| l.uuid.eq_ignore_ascii_case(GRID_UUID))
        .and_then(|l| l.grid.clone())
    else {
        return false;
    };
    let Some(map) = grid::merge(&info, grid::CellRect::between((0, 0), (0, 1))) else {
        return false;
    };
    if data::save_cell_map_in(sub, GRID_UUID, &map).is_err() {
        return false;
    }
    let after = data::load_layouts_in(sub).ok().and_then(|list| {
        list.into_iter()
            .find(|l| l.uuid.eq_ignore_ascii_case(GRID_UUID))
            .and_then(|l| l.grid)
    });
    let map_ok = after.map(|g| g.cell_map == map).unwrap_or(false);
    let kept = fs::read_to_string(sub.join("custom-layouts.json"))
        .map(|raw| raw.contains("extra-node") && raw.contains("unknown-info"))
        .unwrap_or(false);
    let percents_ok = data::save_percents_in(sub, GRID_UUID, &[4000, 6000], &[3500, 6500]).is_ok()
        && data::load_layouts_in(sub)
            .ok()
            .and_then(|list| {
                list.into_iter()
                    .find(|l| l.uuid.eq_ignore_ascii_case(GRID_UUID))
                    .and_then(|l| l.grid)
            })
            .map(|g| g.row_percent == vec![4000, 6000] && g.col_percent == vec![3500, 6500])
            .unwrap_or(false);
    map_ok && kept && percents_ok
}

/// 画布：移动首个分区并新增一个分区后写回 `info.zones`，参考尺寸与未知字段保留。
fn check_canvas(sub: &Path) -> bool {
    let Ok(list) = data::load_layouts_in(sub) else {
        return false;
    };
    let Some(mut info) = list
        .iter()
        .find(|l| l.uuid.eq_ignore_ascii_case(CANVAS_UUID))
        .and_then(|l| l.canvas.clone())
    else {
        return false;
    };
    if info.zones.is_empty() {
        return false;
    }
    info.zones[0] = canvas::moved(info.zones[0], 120, 60, info.ref_w, info.ref_h);
    let (center_x, center_y) = (info.ref_w / 2, info.ref_h / 2);
    canvas::add_at(&mut info, center_x, center_y);
    if data::save_canvas_in(sub, CANVAS_UUID, &info).is_err() {
        return false;
    }
    let after = data::load_layouts_in(sub).ok().and_then(|list| {
        list.into_iter()
            .find(|l| l.uuid.eq_ignore_ascii_case(CANVAS_UUID))
            .and_then(|l| l.canvas)
    });
    let zones_ok = after
        .map(|c| c.zones == info.zones && c.ref_w == info.ref_w && c.ref_h == info.ref_h)
        .unwrap_or(false);
    let kept = fs::read_to_string(sub.join("custom-layouts.json"))
        .map(|raw| raw.contains("\"ref-width\": 1920") && raw.contains("unknown-info"))
        .unwrap_or(false);
    zones_ok && kept
}

/// 默认布局：把网格布局设为水平默认（写 entries）→ 读取回 uuid → 恢复默认移除条目。
fn check_default(sub: &Path) -> bool {
    if data::set_default_in(sub, GRID_UUID, false).is_err() {
        return false;
    }
    let entry = read_json(sub, "default-layouts.json").and_then(|root| {
        let items = root.get("default-layouts")?.as_array()?;
        items
            .iter()
            .find(|n| text(n.get("monitor-configuration-type")) == "horizontal")
            .and_then(|n| n.get("layout"))
            .cloned()
    });
    let Some(layout) = entry else {
        return false;
    };
    let entry_ok = text(layout.get("uuid")).eq_ignore_ascii_case(GRID_UUID)
        && text(layout.get("type")) == "custom"
        && layout.get("spacing").and_then(|v| v.as_i64()) == Some(24)
        && layout.get("show-spacing").and_then(|v| v.as_bool()) == Some(false);
    let (horizontal, vertical) = data::default_uuids_in(sub);
    let read_ok = horizontal
        .as_deref()
        .map(|u| u.eq_ignore_ascii_case(GRID_UUID))
        .unwrap_or(false)
        && vertical.is_none();
    if data::reset_default_in(sub, false).is_err() {
        return false;
    }
    let cleared = data::default_uuids_in(sub).0.is_none();
    entry_ok && read_ok && cleared
}

/// 在隔离子目录里一次跑完三项写回校验；任一失败或异常都记为探针失败。
pub(super) fn check_edits(dir: &Path) -> ProbeResult {
    let sub = dir.join("edits-check");
    if let Err(err) = fs::create_dir_all(&sub) {
        return result(CHECK_NAME, false, err.to_string());
    }
    let outcome = fs::write(sub.join("custom-layouts.json"), fixture())
        .map_err(|err| err.to_string())
        .map(|()| (check_grid(&sub), check_canvas(&sub), check_default(&sub)));
    let _ = fs::remove_dir_all(&sub);
    match outcome {
        Ok((grid_ok, canvas_ok, default_ok)) => result(
            CHECK_NAME,
            grid_ok && canvas_ok && default_ok,
            format!("网格单元格写回={grid_ok} 画布分区写回={canvas_ok} 默认布局写回={default_ok}"),
        ),
        Err(err) => result(CHECK_NAME, false, err),
    }
}
