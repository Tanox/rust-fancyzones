//! 布局编辑器的数据层：读写 `custom-layouts.json` 的布局列表（保留未知字段），
//! 并把网格间距同步到 `applied-layouts.json` 中引用该布局的已套用条目，使本体热加载后立即生效。
//! 写操作（保存/新增/删除）见 `editor_data_ops.rs`，默认布局模板与 GUID 见 `editor_data_new.rs`，
//! 已套用条目同步见 `editor_data_applied.rs`。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::json_util::{flag, number, text};
use crate::store;

use super::canvas::{self, CanvasInfo};
use super::grid::{self, GridInfo};

#[path = "editor_data_applied.rs"]
mod applied;
#[path = "editor_data_canvas.rs"]
mod canvas_io;
#[path = "editor_data_cells.rs"]
mod cells;
#[path = "editor_data_default.rs"]
mod defaults_io;
#[path = "editor_data_new.rs"]
mod new;
#[path = "editor_data_ops.rs"]
mod ops;
#[path = "editor_data_percents.rs"]
mod percents;

pub(crate) use canvas_io::{save_canvas, save_canvas_in};
pub(crate) use cells::{save_cell_map, save_cell_map_in};
pub(crate) use defaults_io::{
    default_uuids, default_uuids_in, reset_default, reset_default_in, set_default, set_default_in,
};
pub(crate) use ops::{
    add_layout_from, add_layout_in, delete_layout, delete_layout_in, save_edit, save_edit_in,
};
pub(crate) use percents::{save_percents, save_percents_in};

/// 间距允许范围（配置里存在负值历史数据，保留下限以兼容）。
pub(crate) const MIN_SPACING: i32 = -100;
pub(crate) const MAX_SPACING: i32 = 400;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EditorLayout {
    pub(crate) uuid: String,
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) spacing: i32,
    pub(crate) show_spacing: bool,
    pub(crate) sensitivity_radius: i32,
    /// 网格布局的单元格信息（画布 / 非法网格为 None）。
    pub(crate) grid: Option<GridInfo>,
    /// 画布布局的参考坐标分区（网格 / 非法画布为 None）。
    pub(crate) canvas: Option<CanvasInfo>,
}

pub(crate) fn layouts_file_in(dir: &Path) -> PathBuf {
    dir.join("custom-layouts.json")
}

pub(crate) fn load_layouts() -> Result<Vec<EditorLayout>, String> {
    load_layouts_in(&store::config_dir())
}

/// 读取目录下的全部自定义布局；文件缺失视为空列表，解析失败返回原因。
pub(crate) fn load_layouts_in(dir: &Path) -> Result<Vec<EditorLayout>, String> {
    let path = layouts_file_in(dir);
    let raw = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("读取 custom-layouts.json 失败：{err}")),
    };
    let root: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("解析 custom-layouts.json 失败：{err}"))?;
    let items = root
        .get("custom-layouts")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(items
        .iter()
        .filter(|v| !v.is_null())
        .map(parse_layout)
        .collect())
}

fn parse_layout(node: &Value) -> EditorLayout {
    let info = node.get("info");
    let pick = |key: &str| info.and_then(|i| i.get(key));
    let kind = text(node.get("type")).to_ascii_lowercase();
    let grid = if kind == "grid" {
        info.and_then(grid::parse)
    } else {
        None
    };
    let canvas = if kind == "canvas" {
        info.and_then(canvas::parse)
    } else {
        None
    };
    EditorLayout {
        uuid: text(node.get("uuid")),
        name: text(node.get("name")),
        kind,
        spacing: number(pick("spacing"), 16),
        show_spacing: flag(pick("show-spacing"), true),
        sensitivity_radius: number(pick("sensitivity-radius"), 20),
        grid,
        canvas,
    }
}

#[cfg(test)]
#[path = "editor_data_default_tests.rs"]
mod default_tests;
#[cfg(test)]
#[path = "editor_data_ops_tests.rs"]
mod ops_tests;
#[cfg(test)]
#[path = "editor_data_test_support.rs"]
mod test_support;
#[cfg(test)]
#[path = "editor_data_tests.rs"]
mod tests;
