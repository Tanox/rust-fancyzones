//! 内置布局（rows / columns / grid / priority-grid / focus）分区生成，
//! 对齐本体 `LayoutConfigurator` 的默认形状。

use crate::backend::ZoneRect;

use super::parse::{equal_edges, grid_from_map};

/// grid / priority-grid 默认网格形状：`rows` 取 `count / rows >= rows` 的最大值。
fn grid_shape(count: usize) -> (usize, usize) {
    let mut rows = 1usize;
    while count / rows >= rows {
        rows += 1;
    }
    rows -= 1;
    if rows == 0 {
        rows = 1;
    }
    let mut cols = count / rows;
    if !count.is_multiple_of(rows) {
        cols += 1;
    }
    (rows, cols.max(1))
}

/// 默认 grid：末尾多出的格映射到最后一个分区（与本体 Grid() 的 index-- 一致）。
pub(super) fn default_grid_zones(count: usize) -> Vec<ZoneRect> {
    let (rows, cols) = grid_shape(count);
    let mut map = vec![vec![0i32; cols]; rows];
    let mut index = 0i32;
    for row in map.iter_mut() {
        for cell in row.iter_mut() {
            *cell = index;
            if index < count as i32 - 1 {
                index += 1;
            }
        }
    }
    grid_from_map(rows, cols, &equal_edges(rows), &equal_edges(cols), &map)
}

/// 均分网格（rows 布局 = N 行 1 列；columns 布局 = 1 行 N 列）。
pub(super) fn uniform_zones(rows: usize, cols: usize) -> Vec<ZoneRect> {
    let mut zones = Vec::with_capacity(rows * cols);
    let row_edges = equal_edges(rows);
    let col_edges = equal_edges(cols);
    for r in 0..rows {
        for c in 0..cols {
            zones.push(ZoneRect {
                left: col_edges[c],
                top: row_edges[r],
                right: col_edges[c + 1],
                bottom: row_edges[r + 1],
            });
        }
    }
    zones
}

/// Focus 布局：左侧主分区占 50% 宽，右侧按 `count-1` 等分（count<=1 时整屏一个分区）。
pub(super) fn focus_zones(count: usize) -> Vec<ZoneRect> {
    if count <= 1 {
        return vec![ZoneRect {
            left: 0.0,
            top: 0.0,
            right: 1.0,
            bottom: 1.0,
        }];
    }
    let mut zones = Vec::with_capacity(count);
    zones.push(ZoneRect {
        left: 0.0,
        top: 0.0,
        right: 0.5,
        bottom: 1.0,
    });
    let side = (count - 1) as f32;
    for i in 0..(count - 1) {
        zones.push(ZoneRect {
            left: 0.5,
            top: i as f32 / side,
            right: 1.0,
            bottom: (i + 1) as f32 / side,
        });
    }
    zones
}
