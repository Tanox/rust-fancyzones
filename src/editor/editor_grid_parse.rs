//! 网格 `info` 节点解析：rows/columns、百分比列表与 `cell-child-map`。
//! 行列上限、整数列表与单元格表解析在 `zone_geometry\grid_spec.rs`（与本体套用共用），
//! 这里只负责把百分比补齐为 10000 基数（编辑器调整边线时的口径）。

use serde_json::Value;

use crate::editor_templates::equal_percent;
use crate::zone_geometry::grid_spec;

use super::{normalize, GridInfo};

/// 解析 `info` 节点；rows/columns 缺失或为 0 时返回 None（不可按网格编辑）。
pub(crate) fn parse(info: &Value) -> Option<GridInfo> {
    let (rows, cols) = grid_spec::dims(info)?;
    Some(GridInfo {
        rows,
        cols,
        row_percent: percents(info.get("rows-percentage"), rows),
        col_percent: percents(info.get("columns-percentage"), cols),
        cell_map: normalize(&grid_spec::cell_map(info.get("cell-child-map"), rows, cols)),
    })
}

/// 百分比列表：长度不符或总和为 0 时退回 10000 基数的均分值。
fn percents(value: Option<&Value>, count: usize) -> Vec<i32> {
    let list = grid_spec::int_list(value);
    let total: i64 = list.iter().map(|&p| i64::from(p.max(0))).sum();
    if list.len() == count && total > 0 {
        list
    } else {
        equal_percent(count)
    }
}
