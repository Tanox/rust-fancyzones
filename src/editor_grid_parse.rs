//! 网格 `info` 节点解析：rows/columns、百分比列表与 `cell-child-map`，
//! 缺失或形状不符的字段按均分 / 行优先编号补齐（与 `zone_geometry` 的容错一致）。

use serde_json::Value;

use crate::editor_templates::equal_percent;
use crate::json_util::number;

use super::{normalize, GridInfo};

/// 解析 `info` 节点；rows/columns 缺失或为 0 时返回 None（不可按网格编辑）。
pub(crate) fn parse(info: &Value) -> Option<GridInfo> {
    let rows = number(info.get("rows"), 0).clamp(0, 256) as usize;
    let cols = number(info.get("columns"), 0).clamp(0, 256) as usize;
    if rows == 0 || cols == 0 {
        return None;
    }
    let row_percent = percents(info.get("rows-percentage"), rows);
    let col_percent = percents(info.get("columns-percentage"), cols);
    let raw = raw_map(info.get("cell-child-map"), rows, cols);
    Some(GridInfo {
        rows,
        cols,
        row_percent,
        col_percent,
        cell_map: normalize(&raw),
    })
}

fn percents(value: Option<&Value>, count: usize) -> Vec<i32> {
    let list: Vec<i32> = value
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    item.as_i64()
                        .map(|n| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
                        .unwrap_or(0)
                })
                .collect()
        })
        .unwrap_or_default();
    let total: i64 = list.iter().map(|&p| i64::from(p.max(0))).sum();
    if list.len() == count && total > 0 {
        list
    } else {
        equal_percent(count)
    }
}

fn raw_map(value: Option<&Value>, rows: usize, cols: usize) -> Vec<Vec<i32>> {
    let Some(lines) = value.and_then(|v| v.as_array()) else {
        return row_major(rows, cols);
    };
    if lines.len() != rows {
        return row_major(rows, cols);
    }
    let mut out = Vec::with_capacity(rows);
    for (r, line) in lines.iter().enumerate() {
        let Some(cells) = line.as_array() else {
            return row_major(rows, cols);
        };
        if cells.len() != cols {
            return row_major(rows, cols);
        }
        out.push(
            cells
                .iter()
                .enumerate()
                .map(|(c, cell)| {
                    cell.as_i64()
                        .map(|n| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
                        .unwrap_or((r * cols + c) as i32)
                })
                .collect(),
        );
    }
    out
}

fn row_major(rows: usize, cols: usize) -> Vec<Vec<i32>> {
    (0..rows)
        .map(|r| (0..cols).map(|c| (r * cols + c) as i32).collect())
        .collect()
}
