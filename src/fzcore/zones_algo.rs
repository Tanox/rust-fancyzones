//! 重叠分区选择算法：对齐上游 `ZoneSelectionAlgorithms`（Layout.cpp）。
//! 仅在多个分区命中且互相重叠时调用，返回 `captured` 中的下标。

use windows::Win32::Foundation::{POINT, RECT};

use super::PixelZone;

/// 上游 `OVERLAPPING_CENTERS_SENSITIVITY`：中心点距离平方小于等于该值时改用面积比较。
const OVERLAPPING_CENTERS_SENSITIVITY: i64 = 75;

fn area(rect: &RECT) -> i64 {
    let w = (rect.right - rect.left).max(0) as i64;
    let h = (rect.bottom - rect.top).max(0) as i64;
    w * h
}

fn center(rect: &RECT) -> (i32, i32) {
    ((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2)
}

fn dist_sq(a: (i32, i32), b: (i32, i32)) -> i64 {
    let dx = (a.0 - b.0) as i64;
    let dy = (a.1 - b.1) as i64;
    dx * dx + dy * dy
}

fn select_by(
    zones: &[PixelZone],
    captured: &[usize],
    better: impl Fn(&RECT, &RECT) -> bool,
) -> usize {
    let mut chosen = 0;
    for i in 1..captured.len() {
        if better(&zones[captured[i]].rect, &zones[captured[chosen]].rect) {
            chosen = i;
        }
    }
    chosen
}

/// Positional：把命中分区各按 `radius / 2` 扩张后求交，按交点区域沿长边等分，取光标所在子区。
fn positional_zone(zones: &[PixelZone], captured: &[usize], pt: POINT, radius: i32) -> usize {
    let half = radius / 2;
    let expand = |rect: &RECT| RECT {
        left: rect.left - half,
        top: rect.top - half,
        right: rect.right + half,
        bottom: rect.bottom + half,
    };
    let mut overlap = expand(&zones[captured[0]].rect);
    for &idx in captured.iter().skip(1) {
        let cur = expand(&zones[idx].rect);
        overlap.left = overlap.left.max(cur.left);
        overlap.top = overlap.top.max(cur.top);
        overlap.right = overlap.right.min(cur.right);
        overlap.bottom = overlap.bottom.min(cur.bottom);
    }
    let width = (overlap.right - overlap.left).max(1) as i64;
    let height = (overlap.bottom - overlap.top).max(1) as i64;
    let vertical_split = height > width;
    let raw = if vertical_split {
        (pt.y as i64 - overlap.top as i64) * captured.len() as i64 / height
    } else {
        (pt.x as i64 - overlap.left as i64) * captured.len() as i64 / width
    };
    raw.clamp(0, captured.len() as i64 - 1) as usize
}

/// 按 `algorithm` 在命中的重叠分区中选一个：0=最小面积、1=最大面积、2=按位置、3=最近中心。
pub(super) fn pick(
    zones: &[PixelZone],
    captured: &[usize],
    pt: POINT,
    radius: i32,
    algorithm: i32,
) -> usize {
    match algorithm {
        1 => select_by(zones, captured, |a, b| area(a) > area(b)),
        2 => positional_zone(zones, captured, pt, radius),
        3 => select_by(zones, captured, |a, b| {
            let ca = center(a);
            let cb = center(b);
            if dist_sq(ca, cb) > OVERLAPPING_CENTERS_SENSITIVITY {
                dist_sq(ca, (pt.x, pt.y)) < dist_sq(cb, (pt.x, pt.y))
            } else {
                area(a) < area(b)
            }
        }),
        _ => select_by(zones, captured, |a, b| area(a) < area(b)),
    }
}
