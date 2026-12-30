//! 网格行列百分比写回：只改目标布局 `info.rows-percentage` / `columns-percentage`，保留其它字段与未知字段。

use std::path::Path;

use serde_json::json;

use crate::json_util::text;
use crate::store;

use super::layouts_file_in;
use super::ops::{find_layout, read_root, write_json};

pub(crate) fn save_percents(
    uuid: &str,
    row_percent: &[i32],
    col_percent: &[i32],
) -> Result<(), String> {
    save_percents_in(&store::config_dir(), uuid, row_percent, col_percent)
}

pub(crate) fn save_percents_in(
    dir: &Path,
    uuid: &str,
    row_percent: &[i32],
    col_percent: &[i32],
) -> Result<(), String> {
    if row_percent.is_empty()
        || col_percent.is_empty()
        || row_percent.iter().chain(col_percent).any(|&p| p <= 0)
    {
        return Err("行列百分比必须为正整数".to_string());
    }
    let file = layouts_file_in(dir);
    let mut root = read_root(&file, false)?;
    {
        let node = find_layout(&mut root, uuid).ok_or_else(|| format!("找不到布局：{uuid}"))?;
        if !text(node.get("type")).eq_ignore_ascii_case("grid") {
            return Err("只有网格布局支持调整行列比例".to_string());
        }
        let info = node
            .get_mut("info")
            .and_then(|value| value.as_object_mut())
            .ok_or_else(|| "布局缺少 info 对象，无法写入行列比例".to_string())?;
        info.insert("rows-percentage".into(), json!(row_percent));
        info.insert("columns-percentage".into(), json!(col_percent));
    }
    write_json(&file, &root)
}

#[cfg(test)]
#[path = "editor_data_percents_tests.rs"]
mod tests;
