//! 分区命中测试与方向导航（键盘吸附用）。

use windows::Win32::Foundation::{POINT, RECT};

use super::PixelZone;

fn area(rect: &RECT) -> i64 {
    let w = (rect.right - rect.left).max(0) as i64;
    let h = (rect.bottom - rect.top).max(0) as i64;
    w * h
}

fn center_distance(rect: &RECT, pt: POINT) -> i64 {
    let cx = (rect.left + rect.right) / 2;
    let cy = (rect.top + rect.bottom) / 2;
    let dx = (pt.x - cx) as i64;
    let dy = (pt.y - cy) as i64;
    dx * dx + dy * dy
}

fn inside(rect: &RECT, pt: POINT, expand: i32) -> bool {
    pt.x >= rect.left - expand
        && pt.x <= rect.right + expand
        && pt.y >= rect.top - expand
        && pt.y <= rect.bottom + expand
}

/// 光标在屏幕坐标 `pt` 命中哪个分区。
/// `algorithm`：0=最小面积、1=最大面积、2=按位置（返回包含点的最小分区）、3=最近中心。
pub fn zone_at(
    zones: &[PixelZone],
    pt: POINT,
    sensitivity_radius: i32,
    algorithm: i32,
) -> Option<usize> {
    if zones.is_empty() {
        return None;
    }
    let radius = sensitivity_radius.max(0);
    let mut captured: Vec<usize> = Vec::new();
    for (i, zone) in zones.iter().enumerate() {
        if inside(&zone.rect, pt, radius / 2) {
            captured.push(i);
        }
    }
    if captured.is_empty() {
        return None;
    }
    let pick = |cmp: &dyn Fn(&PixelZone, &PixelZone) -> bool| -> usize {
        let mut chosen = captured[0];
        for &idx in captured.iter().skip(1) {
            let (a, b) = (&zones[idx], &zones[chosen]);
            if cmp(a, b) {
                chosen = idx;
            }
        }
        chosen
    };
    let chosen = match algorithm {
        1 => pick(&|a, b| area(&a.rect) > area(&b.rect)),
        3 => pick(&|a, b| center_distance(&a.rect, pt) < center_distance(&b.rect, pt)),
        // Smallest / Positional：优先包含点的最小分区
        0 | 2 => pick(&|a, b| {
            let a_in = inside(&a.rect, pt, 0);
            let b_in = inside(&b.rect, pt, 0);
            match (a_in, b_in) {
                (true, false) => true,
                (false, true) => false,
                _ => area(&a.rect) < area(&b.rect),
            }
        }),
        _ => pick(&|a, b| area(&a.rect) < area(&b.rect)),
    };
    Some(zones[chosen].id)
}

/// 多选区间（对齐上游 `Layout::GetCombinedZoneRange`）：取 `initial` 与 `current`
/// 命中的分区并集的最小包围矩形，返回所有完整落在该矩形内的分区编号。
pub fn combined_zone_range(
    zones: &[PixelZone],
    initial: &[usize],
    current: &[usize],
) -> Vec<usize> {
    let mut bounds: Option<RECT> = None;
    for id in initial.iter().chain(current.iter()) {
        if let Some(zone) = zones.iter().find(|z| z.id == *id) {
            let rect = &zone.rect;
            bounds = Some(match bounds {
                None => *rect,
                Some(b) => RECT {
                    left: b.left.min(rect.left),
                    top: b.top.min(rect.top),
                    right: b.right.max(rect.right),
                    bottom: b.bottom.max(rect.bottom),
                },
            });
        }
    }
    let Some(b) = bounds else {
        return Vec::new();
    };
    zones
        .iter()
        .filter(|z| {
            b.left <= z.rect.left
                && z.rect.right <= b.right
                && b.top <= z.rect.top
                && z.rect.bottom <= b.bottom
        })
        .map(|z| z.id)
        .collect()
}

/// 键盘吸附：在 `dir`（VK_LEFT/RIGHT/UP/DOWN）方向上找下一个分区。
/// `anchor` 为当前窗口矩形（未吸附时）或当前分区矩形。
pub fn zone_in_direction(
    zones: &[PixelZone],
    anchor: &RECT,
    current_zone: Option<usize>,
    vk: u32,
) -> Option<usize> {
    let ax = (anchor.left + anchor.right) / 2;
    let ay = (anchor.top + anchor.bottom) / 2;
    let horizontal = vk == 0x25 || vk == 0x27; // LEFT / RIGHT
                                               // 若当前分区与窗口中心重合，则用分区中心连线找相邻分区，避免原地打转
    let current = current_zone.and_then(|id| zones.iter().find(|z| z.id == id));
    let (ox, oy) = match current {
        Some(z) => (
            (z.rect.left + z.rect.right) / 2,
            (z.rect.top + z.rect.bottom) / 2,
        ),
        None => (ax, ay),
    };
    let mut best: Option<(usize, i64, i64)> = None;
    for zone in zones {
        if Some(zone.id) == current_zone {
            continue;
        }
        let cx = (zone.rect.left + zone.rect.right) / 2;
        let cy = (zone.rect.top + zone.rect.bottom) / 2;
        let (primary, secondary) = if horizontal {
            (cx - ox, (cy - oy).abs())
        } else {
            (cy - oy, (cx - ox).abs())
        };
        let in_dir = match vk {
            0x25 | 0x26 => primary < 0, // LEFT / UP
            0x27 | 0x28 => primary > 0, // RIGHT / DOWN
            _ => false,
        };
        if !in_dir {
            continue;
        }
        let key = (primary.abs() as i64, secondary as i64);
        if best
            .map(|(_, p, s)| (key.0, key.1) < (p, s))
            .unwrap_or(true)
        {
            best = Some((zone.id, key.0, key.1));
        }
    }
    best.map(|(id, _, _)| id)
}
