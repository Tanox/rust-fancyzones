//! 键盘吸附几何：对齐上游 `ChooseNextZoneByPosition`（椭圆距离）、
//! `PrepareRectForCycling`（循环前位移）、`MoveByDirectionAndIndex`（按序号）与
//! `OrderMonitors`（显示器排序）。

use windows::Win32::Foundation::RECT;

use crate::fzcore::monitor::{self, MonitorGeom};

const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_DOWN: u32 = 0x28;

fn rect_center(rect: &RECT) -> (f64, f64) {
    (
        0.5 * rect.left as f64 + 0.5 * rect.right as f64,
        0.5 * rect.top as f64 + 0.5 * rect.bottom as f64,
    )
}

fn direction(vk: u32) -> Option<(f64, f64)> {
    match vk {
        VK_UP => Some((0.0, -1.0)),
        VK_DOWN => Some((0.0, 1.0)),
        VK_LEFT => Some((-1.0, 0.0)),
        VK_RIGHT => Some((1.0, 0.0)),
        _ => None,
    }
}

/// 选中方向上的下一个分区位置（按椭圆等距线距离，而非直线距离）。
pub(super) fn choose_next_zone(vk: u32, window: &RECT, zones: &[RECT]) -> Option<usize> {
    let (dx, dy) = direction(vk)?;
    let (wx, wy) = rect_center(window);
    let eccentricity = 2.0_f64;
    let mut best: Option<(usize, f64)> = None;
    for (i, zone) in zones.iter().enumerate() {
        let (cx, cy) = rect_center(zone);
        // 上游给候选中心实部加 0.001*(i+1) 偏移，区分完全重合的分区
        let zx = cx + 0.001 * (i as f64 + 1.0) - wx;
        let zy = cy - wy;
        let scalar = dx * zx + dy * zy;
        if scalar <= 0.0 {
            continue;
        }
        let len = (zx * zx + zy * zy).sqrt();
        if len <= f64::EPSILON {
            continue;
        }
        let cos = (scalar / len).clamp(-1.0, 1.0);
        let tan_angle = cos.acos().tan().abs();
        if tan_angle > 10.0 {
            continue;
        }
        let intersect =
            2.0 * eccentricity / (1.0 + eccentricity * eccentricity * tan_angle * tan_angle);
        let dist = scalar / intersect;
        if !dist.is_finite() {
            continue;
        }
        if best.map(|(_, d)| dist < d).unwrap_or(true) {
            best = Some((i, dist));
        }
    }
    best.map(|(i, _)| i)
}

/// 到边界后从反方向屏外重新开始：按方向平移窗口矩形一个工作区宽/高。
pub(super) fn prepare_rect_for_cycling(window: RECT, work: &RECT, vk: u32) -> RECT {
    let mut dx = 0;
    let mut dy = 0;
    match vk {
        VK_UP => dy = work.bottom - work.top,
        VK_DOWN => dy = work.top - work.bottom,
        VK_LEFT => dx = work.right - work.left,
        VK_RIGHT => dx = work.left - work.right,
        _ => {}
    }
    RECT {
        left: window.left + dx,
        right: window.right + dx,
        top: window.top + dy,
        bottom: window.bottom + dy,
    }
}

/// 按分区序号的键盘吸附目标位置（`ids` 为布局分区编号列表，`assigned` 为当前分区集合）。
/// 未吸附时向左落最后一个分区、向右落第一个；到达边界时只有 `cycle` 才绕回。
pub(super) fn index_target(
    vk: u32,
    assigned: &[usize],
    ids: &[usize],
    cycle: bool,
) -> Option<usize> {
    let n = ids.len();
    if n == 0 || (vk != VK_LEFT && vk != VK_RIGHT) {
        return None;
    }
    let left = vk == VK_LEFT;
    if assigned.is_empty() {
        return Some(if left { n - 1 } else { 0 });
    }
    let pos = ids.iter().position(|id| *id == assigned[0])?;
    if (left && pos == 0) || (!left && pos + 1 == n) {
        if !cycle {
            return None;
        }
        return Some(if left { n - 1 } else { 0 });
    }
    Some(if left { pos - 1 } else { pos + 1 })
}

/// 上游 `OrderMonitors`：按遮挡关系拓扑排序，同层取 `(top, left)` 字典序最小者。
pub(super) fn order_monitors(rects: &[RECT]) -> Vec<usize> {
    let n = rects.len();
    let mut blocking = vec![vec![false; n]; n];
    let mut counts = vec![0usize; n];
    for i in 0..n {
        for j in 0..n {
            if i != j && rects[i].top < rects[j].bottom && rects[i].left < rects[j].right {
                blocking[i][j] = true;
                counts[j] += 1;
            }
        }
    }
    let mut used = vec![false; n];
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let mut candidates: Vec<usize> = (0..n).filter(|&i| !used[i] && counts[i] == 0).collect();
        if candidates.is_empty() {
            candidates = (0..n).filter(|&i| !used[i]).collect();
        }
        let Some(&smallest) = candidates
            .iter()
            .min_by_key(|&&i| (rects[i].top, rects[i].left))
        else {
            break;
        };
        used[smallest] = true;
        out.push(smallest);
        for (i, blocked) in blocking[smallest].iter().enumerate() {
            if *blocked && counts[i] > 0 {
                counts[i] -= 1;
            }
        }
    }
    out
}

/// 按 `OrderMonitors` 顺序返回全部显示器（多显示器键盘序号吸附用）。
pub(super) fn ordered_monitors() -> Vec<MonitorGeom> {
    let monitors = monitor::all();
    let rects: Vec<RECT> = monitors.iter().map(|m| m.work).collect();
    order_monitors(&rects)
        .into_iter()
        .map(|i| monitors[i].clone())
        .collect()
}

#[cfg(test)]
#[path = "commands_geom_tests.rs"]
mod tests;
