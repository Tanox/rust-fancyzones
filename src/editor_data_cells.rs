//! 网格布局单元格映射写回：只改目标布局 `info.cell-child-map`，保留其它字段与未知字段。

use std::path::Path;

use serde_json::json;

use crate::json_util::text;
use crate::store;

use super::layouts_file_in;
use super::ops::{find_layout, read_root, write_json};

pub(crate) fn save_cell_map(uuid: &str, map: &[Vec<i32>]) -> Result<(), String> {
    save_cell_map_in(&store::config_dir(), uuid, map)
}

pub(crate) fn save_cell_map_in(dir: &Path, uuid: &str, map: &[Vec<i32>]) -> Result<(), String> {
    let cols = map.first().map(|row| row.len()).unwrap_or(0);
    if map.is_empty() || cols == 0 || map.iter().any(|row| row.len() != cols) {
        return Err("单元格映射尺寸不合法".to_string());
    }
    let file = layouts_file_in(dir);
    let mut root = read_root(&file, false)?;
    {
        let node = find_layout(&mut root, uuid).ok_or_else(|| format!("找不到布局：{uuid}"))?;
        if !text(node.get("type")).eq_ignore_ascii_case("grid") {
            return Err("只有网格布局支持单元格编辑".to_string());
        }
        let info = node
            .get_mut("info")
            .and_then(|value| value.as_object_mut())
            .ok_or_else(|| "布局缺少 info 对象，无法写入单元格".to_string())?;
        info.insert("cell-child-map".into(), json!(map));
    }
    write_json(&file, &root)
}

#[cfg(test)]
#[path = "editor_data_cells_tests.rs"]
mod tests;
