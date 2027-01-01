//! 网格 `info` 节点解析的共用实现：行列上限、整数列表、`cell-child-map` 与百分比边界换算。
//!
//! 本体套用（`zone_geometry\parse_grid.rs::grid_zones`）与布局编辑器（`editor_grid_parse.rs::parse`）
//! 解析的是同一份 `custom-layouts.json` 节点，容错口径必须一致，因此实现只此一份。

use serde_json::Value;

use crate::json_util::number;

/// 行列上限：异常配置也不得让分区数量膨胀（256 已远超任何真实布局）。
pub(crate) const MAX_DIM: i32 = 256;

/// 取 `rows` / `columns`（钳到 [`MAX_DIM`]）；缺失、非正数或任一为 0 时返回 None。
pub(crate) fn dims(info: &Value) -> Option<(usize, usize)> {
    let rows = number(info.get("rows"), 0).clamp(0, MAX_DIM) as usize;
    let cols = number(info.get("columns"), 0).clamp(0, MAX_DIM) as usize;
    (rows > 0 && cols > 0).then_some((rows, cols))
}

/// 解析整数数组：越界值钳到 `i32` 范围，非整数值算 0；不是数组时返回空列表。
pub(crate) fn int_list(value: Option<&Value>) -> Vec<i32> {
    value
        .and_then(|v| v.as_array())
        .map(|items| items.iter().map(i32_of).collect())
        .unwrap_or_default()
}

/// 解析 `cell-child-map`：形状（行数 / 每行列数）不符时退回行优先编号，每格一个独立分区。
pub(crate) fn cell_map(value: Option<&Value>, rows: usize, cols: usize) -> Vec<Vec<i32>> {
    if let Some(lines) = value.and_then(|v| v.as_array()) {
        if lines.len() == rows {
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
                        .map(|(c, cell)| match cell.as_i64() {
                            Some(n) => clamp_i32(n),
                            None => (r * cols + c) as i32,
                        })
                        .collect(),
                );
            }
            return out;
        }
    }
    row_major(rows, cols)
}

/// 行优先编号的单元格表（每格一个分区）。
fn row_major(rows: usize, cols: usize) -> Vec<Vec<i32>> {
    (0..rows)
        .map(|r| (0..cols).map(|c| (r * cols + c) as i32).collect())
        .collect()
}

/// 均分边界 `0.0 … 1.0`（`count + 1` 个）。
pub(crate) fn equal_edges(count: usize) -> Vec<f32> {
    if count == 0 {
        return vec![0.0];
    }
    let mut out = vec![0.0f32; count + 1];
    for (i, edge) in out.iter_mut().enumerate().skip(1) {
        *edge = i as f32 / count as f32;
    }
    out[count] = 1.0;
    out
}

/// 百分比列表转累积边界（0.0–1.0）：长度不符或总和为 0 时退化为均分，否则按实际总和归一化。
pub(crate) fn edges(percents: &[i32], count: usize) -> Vec<f32> {
    if percents.len() != count || count == 0 {
        return equal_edges(count);
    }
    let positive: Vec<f32> = percents.iter().map(|&p| p.max(0) as f32).collect();
    let total: f32 = positive.iter().sum();
    if total <= 0.0 {
        return equal_edges(count);
    }
    let mut out = vec![0.0f32; count + 1];
    let mut acc = 0.0f32;
    for i in 0..count {
        acc += positive[i];
        out[i + 1] = (acc / total).clamp(0.0, 1.0);
    }
    out[count] = 1.0;
    out
}

fn i32_of(item: &Value) -> i32 {
    item.as_i64().map(clamp_i32).unwrap_or(0)
}

fn clamp_i32(n: i64) -> i32 {
    n.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[cfg(test)]
#[path = "grid_spec_tests.rs"]
mod tests;
