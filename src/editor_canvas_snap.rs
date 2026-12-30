//! 画布拖动/缩放的磁吸对齐：分区候选边（边/中线）吸附到参考区域边界、中线与其它分区的边缘。

use super::canvas::{Anchor, CanvasInfo, CanvasZone};

/// 预览区磁吸阈值（像素）。
const SNAP_PX: i32 = 8;

/// 预览区像素阈值换算为参考坐标阈值（至少 1）。
pub(crate) fn threshold(work_w: i32, work_h: i32, info: &CanvasInfo) -> (i32, i32) {
    let tx = (SNAP_PX * info.ref_w / work_w.max(1)).max(1);
    let ty = (SNAP_PX * info.ref_h / work_h.max(1)).max(1);
    (tx, ty)
}

fn lines_x(info: &CanvasInfo, skip: usize) -> Vec<i32> {
    let mut lines = vec![0, info.ref_w / 2, info.ref_w];
    for (index, z) in info.zones.iter().enumerate() {
        if index != skip {
            lines.push(z.x);
            lines.push(z.x + z.w);
        }
    }
    lines
}

fn lines_y(info: &CanvasInfo, skip: usize) -> Vec<i32> {
    let mut lines = vec![0, info.ref_h / 2, info.ref_h];
    for (index, z) in info.zones.iter().enumerate() {
        if index != skip {
            lines.push(z.y);
            lines.push(z.y + z.h);
        }
    }
    lines
}

/// 在阈值内取最小位移把候选坐标吸附到一条参考线；无命中返回 0。
fn best_delta(candidates: &[i32], lines: &[i32], thr: i32) -> i32 {
    let mut best: Option<i32> = None;
    for &c in candidates {
        for &line in lines {
            let delta = line - c;
            if delta.abs() <= thr && best.map(|b| delta.abs() < b.abs()).unwrap_or(true) {
                best = Some(delta);
            }
        }
    }
    best.unwrap_or(0)
}

/// 移动分区的磁吸位移：左边/中线/右边与上边/中线/下边分别吸附。
pub(crate) fn snap_move(
    origin: CanvasZone,
    dx: i32,
    dy: i32,
    info: &CanvasInfo,
    zone: usize,
    thr: (i32, i32),
) -> (i32, i32) {
    let x = origin.x + dx;
    let y = origin.y + dy;
    let xs = [x, x + origin.w / 2, x + origin.w];
    let ys = [y, y + origin.h / 2, y + origin.h];
    (
        dx + best_delta(&xs, &lines_x(info, zone), thr.0),
        dy + best_delta(&ys, &lines_y(info, zone), thr.1),
    )
}

/// 缩放分区的磁吸位移：只吸附正在拖动的边（另一方向未拖动时位移归零）。
pub(crate) fn snap_resize(
    origin: CanvasZone,
    anchor: Anchor,
    dx: i32,
    dy: i32,
    info: &CanvasInfo,
    zone: usize,
    thr: (i32, i32),
) -> (i32, i32) {
    let sx = if anchor.right() {
        dx + best_delta(&[origin.x + origin.w + dx], &lines_x(info, zone), thr.0)
    } else if anchor.left() {
        dx + best_delta(&[origin.x + dx], &lines_x(info, zone), thr.0)
    } else {
        0
    };
    let sy = if anchor.bottom() {
        dy + best_delta(&[origin.y + origin.h + dy], &lines_y(info, zone), thr.1)
    } else if anchor.top() {
        dy + best_delta(&[origin.y + dy], &lines_y(info, zone), thr.1)
    } else {
        0
    };
    (sx, sy)
}

#[cfg(test)]
#[path = "editor_canvas_snap_tests.rs"]
mod tests;
