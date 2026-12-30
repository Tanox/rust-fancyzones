//! 画布磁吸单测：阈值换算、移动吸附参考线与其它分区边缘、缩放只吸附拖动边。

use super::super::canvas::{CanvasInfo, CanvasZone};
use super::*;

fn info(zones: &[(i32, i32, i32, i32)]) -> CanvasInfo {
    CanvasInfo {
        ref_w: 1000,
        ref_h: 1000,
        zones: zones
            .iter()
            .map(|&(x, y, w, h)| CanvasZone { x, y, w, h })
            .collect(),
    }
}

#[test]
fn threshold_scales_with_preview_size() {
    let gi = info(&[]);
    assert_eq!(threshold(800, 500, &gi), (10, 16));
    // 预览比参考尺寸大时阈值至少为 1
    assert_eq!(threshold(4000, 4000, &gi), (2, 2));
    assert_eq!(threshold(0, 0, &gi), (8000, 8000));
}

#[test]
fn snap_move_aligns_to_reference_center_and_other_zone_edges() {
    let gi = info(&[(100, 100, 200, 200), (600, 600, 200, 200)]);
    let origin = gi.zones[0];
    // 右缘 592 距其它分区左缘 600 为 8（阈值 10）→ 吸附后右缘 600（左 400、中线 500）
    assert_eq!(snap_move(origin, 292, 0, &gi, 0, (10, 10)), (300, 0));
    // 远离参考线时不吸附
    assert_eq!(snap_move(origin, 150, 150, &gi, 0, (10, 10)), (150, 150));
    // 自己原有的边不参与吸附（跳过自身）
    assert_eq!(snap_move(origin, 0, 0, &gi, 0, (10, 10)), (0, 0));
    // 中线吸附到参考中线 500：x=395 时中线 495 吸附（同时右缘对齐 600）
    assert_eq!(snap_move(origin, 295, 0, &gi, 0, (10, 10)), (300, 0));
    // 未进入阈值不吸附
    assert_eq!(snap_move(origin, 200, 0, &gi, 0, (10, 10)), (200, 0));
}

#[test]
fn snap_resize_only_moves_the_dragged_edge() {
    let gi = info(&[(100, 100, 200, 200), (600, 600, 200, 200)]);
    let origin = gi.zones[0];
    // 右下角：右缘 592 → 600；下缘留在 300（无参考线命中）
    assert_eq!(
        snap_resize(origin, Anchor::BottomRight, 292, 0, &gi, 0, (10, 10)),
        (300, 0)
    );
    // 左上角：左缘 3 → 0 吸附；上缘未命中
    assert_eq!(
        snap_resize(origin, Anchor::TopLeft, -97, 20, &gi, 0, (10, 10)),
        (-100, 20)
    );
    // 仅水平边锚点：水平位移归零
    assert_eq!(
        snap_resize(origin, Anchor::Top, 40, 0, &gi, 0, (10, 10)),
        (0, 0)
    );
    // 仅垂直边锚点：垂直位移归零
    assert_eq!(
        snap_resize(origin, Anchor::Left, 0, 40, &gi, 0, (10, 10)),
        (0, 0)
    );
}
