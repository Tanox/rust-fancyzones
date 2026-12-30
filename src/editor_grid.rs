//! 编辑器网格布局的单元格模型：归一化信息结构、选区矩形、百分比边界、单元格命中与编号归一。
//! 解析见 `editor_grid_parse.rs`，合并/拆分与选区像素框见 `editor_grid_ops.rs`。

#[path = "editor_grid_parse.rs"]
mod grid_parse;
#[path = "editor_grid_ops.rs"]
mod ops;
#[path = "editor_grid_resize.rs"]
mod resize;

pub(crate) use grid_parse::parse;
pub(crate) use ops::{merge, selection_rect, split};
pub(crate) use resize::{divider_at, resize_percents, Divider};

/// 网格布局编辑所需的归一化信息（百分比与单元格表补齐为 rows×cols）。
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GridInfo {
    pub(crate) rows: usize,
    pub(crate) cols: usize,
    pub(crate) row_percent: Vec<i32>,
    pub(crate) col_percent: Vec<i32>,
    pub(crate) cell_map: Vec<Vec<i32>>,
}

/// 网格上的矩形单元格选区（含首尾行列）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CellRect {
    pub(crate) r0: usize,
    pub(crate) c0: usize,
    pub(crate) r1: usize,
    pub(crate) c1: usize,
}

impl CellRect {
    pub(crate) fn between(a: (usize, usize), b: (usize, usize)) -> Self {
        Self {
            r0: a.0.min(b.0),
            c0: a.1.min(b.1),
            r1: a.0.max(b.0),
            c1: a.1.max(b.1),
        }
    }

    fn single(r: usize, c: usize) -> Self {
        Self {
            r0: r,
            c0: c,
            r1: r,
            c1: c,
        }
    }

    pub(crate) fn is_single_cell(&self) -> bool {
        self.r0 == self.r1 && self.c0 == self.c1
    }

    fn contains(&self, other: &CellRect) -> bool {
        self.r0 <= other.r0 && other.r1 <= self.r1 && self.c0 <= other.c0 && other.c1 <= self.c1
    }

    fn union(&self, other: &CellRect) -> CellRect {
        CellRect {
            r0: self.r0.min(other.r0),
            c0: self.c0.min(other.c0),
            r1: self.r1.max(other.r1),
            c1: self.c1.max(other.c1),
        }
    }
}

/// 百分比列表 → 累积边界（0.0–1.0）；长度不符或总和不为正时退化为均分。
pub(crate) fn edges(percent: &[i32]) -> Vec<f32> {
    let total: f32 = percent.iter().map(|&p| p.max(0) as f32).sum();
    if percent.is_empty() || total <= 0.0 {
        return vec![0.0, 1.0];
    }
    let mut out = vec![0.0f32; percent.len() + 1];
    let mut acc = 0.0f32;
    for (i, &p) in percent.iter().enumerate() {
        acc += p.max(0) as f32;
        out[i + 1] = (acc / total).clamp(0.0, 1.0);
    }
    out[percent.len()] = 1.0;
    out
}

/// 归一化坐标 → 单元格行列；坐标越出工作区返回 None。
pub(crate) fn cell_at(gi: &GridInfo, nx: f32, ny: f32) -> Option<(usize, usize)> {
    if !(0.0..=1.0).contains(&nx) || !(0.0..=1.0).contains(&ny) {
        return None;
    }
    let row = index_at(&edges(&gi.row_percent), ny)?;
    let col = index_at(&edges(&gi.col_percent), nx)?;
    (row < gi.rows && col < gi.cols).then_some((row, col))
}

fn index_at(edges: &[f32], value: f32) -> Option<usize> {
    let count = edges.len().checked_sub(1)?;
    if count == 0 {
        return None;
    }
    let v = value.clamp(0.0, 1.0);
    let mut end = 1;
    while end < count && v >= edges[end] {
        end += 1;
    }
    Some(end - 1)
}

/// 编号按行优先首次出现重排为 0..n（保持矩形尺寸）。
pub(crate) fn normalize(map: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let mut seen: Vec<i32> = Vec::new();
    map.iter()
        .map(|row| {
            row.iter()
                .map(|&id| match seen.iter().position(|&x| x == id) {
                    Some(pos) => pos as i32,
                    None => {
                        seen.push(id);
                        (seen.len() - 1) as i32
                    }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
#[path = "editor_grid_tests.rs"]
mod tests;
