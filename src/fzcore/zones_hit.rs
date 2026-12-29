//! 分区命中测试与方向导航（键盘吸附用）。

use windows::Win32::Foundation::{POINT, RECT};

use super::PixelZone;

fn inside(rect: &RECT, pt: POINT, expand: i32) -> bool {
    pt.x >= rect.left - expand
        && pt.x <= rect.right + expand
        && pt.y >= rect.top - expand
        && pt.y <= rect.bottom + expand
}

/// 严格包含（上游 `strictlyCapturedZones` 判定，右/下边界为开区间）。
fn strictly_inside(rect: &RECT, pt: POINT) -> bool {
    pt.x >= rect.left && pt.x < rect.right && pt.y >= rect.top && pt.y < rect.bottom
}

/// 多个命中分区是否算「重叠」：交集在宽高上都大于灵敏度半径才重叠（对齐上游）。
fn overlapping(zones: &[PixelZone], captured: &[usize], radius: i32) -> bool {
    for i in 0..captured.len() {
        for j in (i + 1)..captured.len() {
            let a = &zones[captured[i]].rect;
            let b = &zones[captured[j]].rect;
            if a.top.max(b.top) + radius < a.bottom.min(b.bottom)
                && a.left.max(b.left) + radius < a.right.min(b.right)
            {
                return true;
            }
        }
    }
    false
}

/// 光标在屏幕坐标 `pt` 命中的所有分区（对齐上游 `Layout::ZonesFromPoint`）：
/// 按灵敏度半径全量扩边捕获；只命中一个且非严格包含时视为未命中；
/// 命中的分区互不重叠时返回全部，重叠时按 `algorithm` 选一个。
/// `algorithm`：0=最小面积、1=最大面积、2=按位置（子区域等分）、3=最近中心。
pub fn zones_at(
    zones: &[PixelZone],
    pt: POINT,
    sensitivity_radius: i32,
    algorithm: i32,
) -> Vec<usize> {
    if zones.is_empty() {
        return Vec::new();
    }
    let radius = sensitivity_radius.max(0);
    let mut captured: Vec<usize> = Vec::new();
    let mut strict = 0usize;
    for (i, zone) in zones.iter().enumerate() {
        if inside(&zone.rect, pt, radius) {
            captured.push(i);
        }
        if strictly_inside(&zone.rect, pt) {
            strict += 1;
        }
    }
    if captured.is_empty() || (captured.len() == 1 && strict == 0) {
        return Vec::new();
    }
    if !overlapping(zones, &captured, radius) {
        return captured.iter().map(|&i| zones[i].id).collect();
    }
    let chosen = super::zones_algo::pick(zones, &captured, pt, radius, algorithm);
    vec![zones[chosen].id]
}

/// 单分区版本（键盘吸附与诊断用）：取 `zones_at` 的首个结果。
pub fn zone_at(
    zones: &[PixelZone],
    pt: POINT,
    sensitivity_radius: i32,
    algorithm: i32,
) -> Option<usize> {
    zones_at(zones, pt, sensitivity_radius, algorithm)
        .into_iter()
        .next()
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
