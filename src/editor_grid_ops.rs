//! 网格编辑的纯操作：选区闭包、合并为一个分区、把合并分区拆回单元格与选区像素框。
//! 对齐上游 `GridData::ComputeClosure`：任何与选区相交却未完整选中的分区都整体并入选区。

use windows::Win32::Foundation::RECT;

use super::{edges, CellRect, GridInfo};

fn zone_bounds(gi: &GridInfo, id: i32) -> Option<CellRect> {
    let mut bounds: Option<CellRect> = None;
    for (r, row) in gi.cell_map.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v != id {
                continue;
            }
            let cell = CellRect::single(r, c);
            bounds = Some(match bounds {
                Some(old) => old.union(&cell),
                None => cell,
            });
        }
    }
    bounds
}

fn clamp_to(gi: &GridInfo, sel: CellRect) -> CellRect {
    CellRect {
        r0: sel.r0.min(gi.rows.saturating_sub(1)),
        r1: sel.r1.min(gi.rows.saturating_sub(1)),
        c0: sel.c0.min(gi.cols.saturating_sub(1)),
        c1: sel.c1.min(gi.cols.saturating_sub(1)),
    }
}

/// 选区闭包：把与选区相交的分区扩展进来，直到选区恰好覆盖若干完整分区。
pub(crate) fn closure(gi: &GridInfo, sel: CellRect) -> CellRect {
    if gi.rows == 0 || gi.cols == 0 {
        return sel;
    }
    let mut rect = clamp_to(gi, sel);
    loop {
        let mut ids: Vec<i32> = Vec::new();
        for row in &gi.cell_map[rect.r0..=rect.r1] {
            for &id in &row[rect.c0..=rect.c1] {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        let mut expanded = rect;
        for id in ids {
            if let Some(b) = zone_bounds(gi, id) {
                if !expanded.contains(&b) {
                    expanded = expanded.union(&b);
                }
            }
        }
        if expanded == rect {
            return rect;
        }
        rect = expanded;
    }
}

/// 把选区（含闭包）内至少两个分区合并为一个；已是单个分区时返回 None。
pub(crate) fn merge(gi: &GridInfo, sel: CellRect) -> Option<Vec<Vec<i32>>> {
    if gi.rows == 0 || gi.cols == 0 {
        return None;
    }
    let rect = closure(gi, sel);
    let mut ids: Vec<i32> = Vec::new();
    for row in &gi.cell_map[rect.r0..=rect.r1] {
        for &id in &row[rect.c0..=rect.c1] {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    if ids.len() < 2 {
        return None;
    }
    let chosen = ids.iter().copied().min().unwrap_or(0);
    let mut map = gi.cell_map.clone();
    for row in &mut map[rect.r0..=rect.r1] {
        for cell in &mut row[rect.c0..=rect.c1] {
            *cell = chosen;
        }
    }
    Some(super::normalize(&map))
}

/// 把包含 (r, c) 的合并分区拆回逐格独立的单格分区；单格分区返回 None。
pub(crate) fn split(gi: &GridInfo, r: usize, c: usize) -> Option<Vec<Vec<i32>>> {
    let id = *gi.cell_map.get(r)?.get(c)?;
    let mut cells = Vec::new();
    for (row, line) in gi.cell_map.iter().enumerate() {
        for (col, &v) in line.iter().enumerate() {
            if v == id {
                cells.push((row, col));
            }
        }
    }
    if cells.len() < 2 {
        return None;
    }
    let mut map = gi.cell_map.clone();
    let mut next = map
        .iter()
        .flatten()
        .copied()
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    for (row, col) in cells {
        if let Some(cell) = map.get_mut(row).and_then(|line| line.get_mut(col)) {
            *cell = next;
            next = next.saturating_add(1);
        }
    }
    Some(super::normalize(&map))
}

/// 选区（含闭包）在预览工作区矩形内的像素框。
pub(crate) fn selection_rect(gi: &GridInfo, sel: CellRect, work_rect: RECT) -> RECT {
    let rect = closure(gi, sel);
    let xe = edges(&gi.col_percent);
    let ye = edges(&gi.row_percent);
    let w = (work_rect.right - work_rect.left) as f32;
    let h = (work_rect.bottom - work_rect.top) as f32;
    let col = |c: usize| xe.get(c).copied().unwrap_or(1.0);
    let row = |r: usize| ye.get(r).copied().unwrap_or(1.0);
    RECT {
        left: work_rect.left + (col(rect.c0) * w).round() as i32,
        top: work_rect.top + (row(rect.r0) * h).round() as i32,
        right: work_rect.left + (col(rect.c1 + 1) * w).round() as i32,
        bottom: work_rect.top + (row(rect.r1 + 1) * h).round() as i32,
    }
}
