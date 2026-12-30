//! 画布分区 8 向缩放手柄命中与按锚点缩放：宽高不小于最小边长并钳制在参考区域内。

use super::{clamp_zone, hits, min_span, CanvasInfo, CanvasZone};

/// 缩放手柄锚点（四角与四边中点共 8 个方向）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Anchor {
    pub(crate) fn left(self) -> bool {
        matches!(self, Anchor::TopLeft | Anchor::Left | Anchor::BottomLeft)
    }

    pub(crate) fn right(self) -> bool {
        matches!(self, Anchor::TopRight | Anchor::Right | Anchor::BottomRight)
    }

    pub(crate) fn top(self) -> bool {
        matches!(self, Anchor::TopLeft | Anchor::Top | Anchor::TopRight)
    }

    pub(crate) fn bottom(self) -> bool {
        matches!(
            self,
            Anchor::BottomLeft | Anchor::Bottom | Anchor::BottomRight
        )
    }
}

/// 光标贴近的边：-1 近低边、1 近高边、0 不在边附近（都近时取更近的一侧）。
fn side(pos: i32, low: i32, high: i32, r: i32) -> i8 {
    let near_low = pos <= low + r;
    let near_high = pos >= high - r;
    match (near_low, near_high) {
        (true, true) => {
            if pos - low <= high - pos {
                -1
            } else {
                1
            }
        }
        (true, false) => -1,
        (false, true) => 1,
        _ => 0,
    }
}

/// 命中的缩放手柄（分区索引与锚点方向）：上层分区优先，手柄半径 `radius` 为参考坐标单位。
pub(crate) fn handle_at(
    info: &CanvasInfo,
    rx: i32,
    ry: i32,
    radius: i32,
) -> Option<(usize, Anchor)> {
    let r = radius.max(1);
    for (index, z) in info.zones.iter().enumerate().rev() {
        if !hits(z, rx, ry) {
            continue;
        }
        let horizontal = side(rx, z.x, z.x + z.w, r);
        let vertical = side(ry, z.y, z.y + z.h, r);
        if horizontal == 0 && vertical == 0 {
            continue;
        }
        let anchor = match (horizontal, vertical) {
            (-1, -1) => Anchor::TopLeft,
            (0, -1) => Anchor::Top,
            (1, -1) => Anchor::TopRight,
            (-1, 0) => Anchor::Left,
            (1, 0) => Anchor::Right,
            (-1, 1) => Anchor::BottomLeft,
            (0, _) => Anchor::Bottom,
            _ => Anchor::BottomRight,
        };
        return Some((index, anchor));
    }
    None
}

/// 按锚点方向缩放分区：移动锚点对应的边，宽高不小于最小边长，边界钳制在参考区域内。
pub(crate) fn resize_zone(
    origin: CanvasZone,
    anchor: Anchor,
    dx: i32,
    dy: i32,
    ref_w: i32,
    ref_h: i32,
) -> CanvasZone {
    let min_w = min_span(ref_w);
    let min_h = min_span(ref_h);
    let mut x = origin.x;
    let mut y = origin.y;
    let mut w = origin.w;
    let mut h = origin.h;
    if anchor.right() {
        let low = (origin.x + min_w).min(ref_w);
        let right = (origin.x + origin.w + dx).clamp(low, ref_w.max(low));
        w = (right - origin.x).max(1);
    } else if anchor.left() {
        let right = origin.x + origin.w;
        let left = (origin.x + dx).clamp(0, (right - min_w).max(0));
        x = left;
        w = (right - left).max(1);
    }
    if anchor.bottom() {
        let low = (origin.y + min_h).min(ref_h);
        let bottom = (origin.y + origin.h + dy).clamp(low, ref_h.max(low));
        h = (bottom - origin.y).max(1);
    } else if anchor.top() {
        let bottom = origin.y + origin.h;
        let top = (origin.y + dy).clamp(0, (bottom - min_h).max(0));
        y = top;
        h = (bottom - top).max(1);
    }
    clamp_zone(CanvasZone { x, y, w, h }, ref_w, ref_h)
}
