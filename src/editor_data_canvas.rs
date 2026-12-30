//! 画布布局分区写回：只改目标布局 `info.zones`（保留 `ref-width` / `ref-height` 与未知字段）。

use std::path::Path;

use serde_json::json;

use crate::json_util::text;
use crate::store;

use super::canvas::CanvasInfo;
use super::layouts_file_in;
use super::ops::{find_layout, read_root, write_json};

pub(crate) fn save_canvas(uuid: &str, canvas: &CanvasInfo) -> Result<(), String> {
    save_canvas_in(&store::config_dir(), uuid, canvas)
}

pub(crate) fn save_canvas_in(dir: &Path, uuid: &str, canvas: &CanvasInfo) -> Result<(), String> {
    if canvas.ref_w <= 0 || canvas.ref_h <= 0 || canvas.zones.is_empty() {
        return Err("画布尺寸或分区列表不合法".to_string());
    }
    if canvas.zones.iter().any(|z| z.w <= 0 || z.h <= 0) {
        return Err("画布分区尺寸不合法".to_string());
    }
    let zones: Vec<_> = canvas
        .zones
        .iter()
        .map(|z| json!({ "X": z.x, "Y": z.y, "width": z.w, "height": z.h }))
        .collect();
    let file = layouts_file_in(dir);
    let mut root = read_root(&file, false)?;
    {
        let node = find_layout(&mut root, uuid).ok_or_else(|| format!("找不到布局：{uuid}"))?;
        if !text(node.get("type")).eq_ignore_ascii_case("canvas") {
            return Err("只有画布布局支持自由分区编辑".to_string());
        }
        let info = node
            .get_mut("info")
            .and_then(|value| value.as_object_mut())
            .ok_or_else(|| "布局缺少 info 对象，无法写入画布分区".to_string())?;
        info.insert("zones".into(), json!(zones));
    }
    write_json(&file, &root)
}

#[cfg(test)]
#[path = "editor_data_canvas_tests.rs"]
mod tests;
