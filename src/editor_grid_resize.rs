//! 网格边线交互的纯逻辑：边线命中、磁吸均分点与相邻两段百分比的重新分配。

use super::{edges, GridInfo};

/// 网格边线：`horizontal` 为水平边线（拖动改 `rows-percentage`），否则为垂直边线（改 `columns-percentage`）；
/// `index` 为边线下标（`1..count`，位于第 `index-1` 段与第 `index` 段之间）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Divider {
    pub(crate) horizontal: bool,
    pub(crate) index: usize,
}

/// 命中光标附近的边线：`thr_x` / `thr_y` 为归一化阈值，按像素距离比例取更近的一条。
pub(crate) fn divider_at(
    gi: &GridInfo,
    nx: f32,
    ny: f32,
    thr_x: f32,
    thr_y: f32,
) -> Option<Divider> {
    if !(0.0..=1.0).contains(&nx) || !(0.0..=1.0).contains(&ny) {
        return None;
    }
    let cols = edges(&gi.col_percent);
    let rows = edges(&gi.row_percent);
    let mut best: Option<(f32, Divider)> = None;
    for index in 1..gi.cols {
        let Some(&edge) = cols.get(index) else {
            continue;
        };
        let ratio = (nx - edge).abs() / thr_x.max(f32::EPSILON);
        if ratio <= 1.0 && best.map(|(b, _)| ratio < b).unwrap_or(true) {
            best = Some((
                ratio,
                Divider {
                    horizontal: false,
                    index,
                },
            ));
        }
    }
    for index in 1..gi.rows {
        let Some(&edge) = rows.get(index) else {
            continue;
        };
        let ratio = (ny - edge).abs() / thr_y.max(f32::EPSILON);
        if ratio <= 1.0 && best.map(|(b, _)| ratio < b).unwrap_or(true) {
            best = Some((
                ratio,
                Divider {
                    horizontal: true,
                    index,
                },
            ));
        }
    }
    best.map(|(_, divider)| divider)
}

/// 把边线拖到归一化位置 `pos`：只重新分配其两侧两段的百分比（保持两段总和），
/// 每段占比不低于总和的 5%，靠近均分位置时磁吸对齐；无变化返回 None。
pub(crate) fn resize_percents(
    gi: &GridInfo,
    divider: Divider,
    pos: f32,
) -> Option<(Vec<i32>, Vec<i32>)> {
    let (percents, count) = if divider.horizontal {
        (&gi.row_percent, gi.rows)
    } else {
        (&gi.col_percent, gi.cols)
    };
    let index = divider.index;
    if index == 0 || index >= count || percents.len() != count {
        return None;
    }
    let total: i32 = percents.iter().map(|&p| p.max(0)).sum();
    if total <= 0 {
        return None;
    }
    let pair = percents[index - 1].max(0) + percents[index].max(0);
    let min_share = (total / 20).max(1);
    if pair < min_share * 2 {
        return None;
    }
    let before: i32 = percents[..index - 1].iter().map(|&p| p.max(0)).sum();
    let raw = (pos.clamp(0.0, 1.0) * total as f32).round() as i32;
    let low = before + min_share;
    let high = before + pair - min_share;
    let mut target = raw.clamp(low, high);
    // 磁吸：靠近该边线的均分位置（index / count）时直接对齐
    let uniform = ((index as f32 / count as f32) * total as f32).round() as i32;
    let magnet = (total / 24).max(1);
    if (target - uniform).abs() <= magnet {
        target = uniform.clamp(low, high);
    }
    let left = target - before;
    let right = pair - left;
    if percents[index - 1] == left && percents[index] == right {
        return None;
    }
    let mut updated = percents.clone();
    updated[index - 1] = left;
    updated[index] = right;
    Some(if divider.horizontal {
        (updated, gi.col_percent.clone())
    } else {
        (gi.row_percent.clone(), updated)
    })
}

#[cfg(test)]
#[path = "editor_grid_resize_tests.rs"]
mod tests;
