//! Priority Grid 1–11 个分区的预定义形状，对齐本体 `LayoutConfigurator.cpp`
//! 的 `predefinedPriorityGridLayouts`（超过 11 个分区时退回普通 Grid）。

use super::parse::{equal_edges, grid_from_map};
use super::ZoneRect;

struct Shape {
    rows: usize,
    cols: usize,
    row_pct: &'static [i32],
    col_pct: &'static [i32],
    cells: &'static [&'static [i32]],
}

const SHAPES: [Shape; 11] = [
    Shape {
        rows: 1,
        cols: 1,
        row_pct: &[10000],
        col_pct: &[10000],
        cells: &[&[0]],
    },
    Shape {
        rows: 1,
        cols: 2,
        row_pct: &[10000],
        col_pct: &[6667, 3333],
        cells: &[&[0, 1]],
    },
    Shape {
        rows: 1,
        cols: 3,
        row_pct: &[10000],
        col_pct: &[2500, 5000, 2500],
        cells: &[&[0, 1, 2]],
    },
    Shape {
        rows: 2,
        cols: 3,
        row_pct: &[5000, 5000],
        col_pct: &[2500, 5000, 2500],
        cells: &[&[0, 1, 2], &[0, 1, 3]],
    },
    Shape {
        rows: 2,
        cols: 3,
        row_pct: &[5000, 5000],
        col_pct: &[2500, 5000, 2500],
        cells: &[&[0, 1, 2], &[3, 1, 4]],
    },
    Shape {
        rows: 3,
        cols: 3,
        row_pct: &[3333, 3334, 3333],
        col_pct: &[2500, 5000, 2500],
        cells: &[&[0, 1, 2], &[0, 1, 3], &[4, 1, 5]],
    },
    Shape {
        rows: 3,
        cols: 3,
        row_pct: &[3333, 3334, 3333],
        col_pct: &[2500, 5000, 2500],
        cells: &[&[0, 1, 2], &[3, 1, 4], &[5, 1, 6]],
    },
    Shape {
        rows: 3,
        cols: 4,
        row_pct: &[3333, 3334, 3333],
        col_pct: &[2500, 2500, 2500, 2500],
        cells: &[&[0, 1, 2, 3], &[4, 1, 2, 5], &[6, 1, 2, 7]],
    },
    Shape {
        rows: 3,
        cols: 4,
        row_pct: &[3333, 3334, 3333],
        col_pct: &[2500, 2500, 2500, 2500],
        cells: &[&[0, 1, 2, 3], &[4, 1, 2, 5], &[6, 1, 7, 8]],
    },
    Shape {
        rows: 3,
        cols: 4,
        row_pct: &[3333, 3334, 3333],
        col_pct: &[2500, 2500, 2500, 2500],
        cells: &[&[0, 1, 2, 3], &[4, 1, 5, 6], &[7, 1, 8, 9]],
    },
    Shape {
        rows: 3,
        cols: 4,
        row_pct: &[3333, 3334, 3333],
        col_pct: &[2500, 2500, 2500, 2500],
        cells: &[&[0, 1, 2, 3], &[4, 1, 5, 6], &[7, 8, 9, 10]],
    },
];

/// 百分比边界（如 `[2500, 5000, 2500]` → `[0, .25, .75, 1]`）。
fn percent_edges(pct: &[i32], count: usize) -> Vec<f32> {
    if pct.len() != count || count == 0 {
        return equal_edges(count.max(1));
    }
    let mut out = vec![0.0f32; count + 1];
    let mut acc = 0i64;
    for i in 0..count {
        acc += pct[i].max(0) as i64;
        out[i + 1] = (acc as f32 / 10000.0).clamp(0.0, 1.0);
    }
    out[count] = 1.0;
    out
}

fn shape_zones(shape: &Shape) -> Vec<ZoneRect> {
    let rows = percent_edges(shape.row_pct, shape.rows);
    let cols = percent_edges(shape.col_pct, shape.cols);
    let map: Vec<Vec<i32>> = shape.cells.iter().map(|row| row.to_vec()).collect();
    grid_from_map(shape.rows, shape.cols, &rows, &cols, &map)
}

/// 1–11 个分区返回本体预定义的优先网格形状。
pub(super) fn priority_grid_zones(count: usize) -> Vec<ZoneRect> {
    if (1..=SHAPES.len()).contains(&count) {
        shape_zones(&SHAPES[count - 1])
    } else {
        super::defaults::default_grid_zones(count)
    }
}
