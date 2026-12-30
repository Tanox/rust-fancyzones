//! 画布布局模型单测：解析容错、命中与手柄优先级、移动/缩放钳制、新增与删除上限。

use serde_json::json;

use super::*;

fn info(ref_w: i32, ref_h: i32, zones: &[(i32, i32, i32, i32)]) -> CanvasInfo {
    CanvasInfo {
        ref_w,
        ref_h,
        zones: zones
            .iter()
            .map(|&(x, y, w, h)| CanvasZone { x, y, w, h })
            .collect(),
    }
}

fn zone(x: i32, y: i32, w: i32, h: i32) -> CanvasZone {
    CanvasZone { x, y, w, h }
}

#[test]
fn parse_reads_zones_and_clamps_into_reference() {
    let parsed = parse(&json!({
        "ref-width": 1000,
        "ref-height": 500,
        "zones": [
            { "X": 100, "Y": 50, "width": 300, "height": 200 },
            { "x": 900, "y": -10, "width": 200, "height": 100 },
            { "X": 0, "Y": 0, "width": 0, "height": 10 },
        ]
    }))
    .unwrap();
    assert_eq!(parsed.ref_w, 1000);
    assert_eq!(parsed.ref_h, 500);
    assert_eq!(parsed.zones.len(), 2);
    assert_eq!(parsed.zones[0], zone(100, 50, 300, 200));
    // 越界分区被钳制在参考区域内
    assert_eq!(parsed.zones[1], zone(800, 0, 200, 100));
    // 无有效分区或无法确定参考尺寸时返回 None
    assert!(parse(&json!({ "ref-width": 1000, "zones": [] })).is_none());
    assert!(parse(&json!({ "zones": [{ "width": 0, "height": 0 }] })).is_none());
}

#[test]
fn parse_derives_missing_reference_size_from_extents() {
    let parsed = parse(&json!({
        "zones": [
            { "X": 10, "Y": 20, "width": 100, "height": 50 },
            { "X": 40, "Y": 10, "width": 80, "height": 100 },
        ]
    }))
    .unwrap();
    assert_eq!((parsed.ref_w, parsed.ref_h), (120, 110));
}

#[test]
fn hit_test_prefers_topmost_zone_and_corner_handle() {
    // 后添加的分区完全盖住先添加的
    let gi = info(1000, 1000, &[(100, 100, 400, 400), (200, 200, 400, 400)]);
    assert_eq!(zone_at(&gi, 300, 300), Some(1));
    assert_eq!(zone_at(&gi, 150, 150), Some(0));
    assert_eq!(zone_at(&gi, 700, 700), None);
    // 手柄在四角与四边中点附近命中（重叠区域优先上层，下层手柄在其未被覆盖的角落命中）
    assert_eq!(handle_at(&gi, 590, 590, 20), Some((1, Anchor::BottomRight)));
    assert_eq!(handle_at(&gi, 490, 490, 20), Some((0, Anchor::BottomRight)));
    assert_eq!(handle_at(&gi, 250, 250, 20), None);
    assert_eq!(handle_at(&gi, 790, 790, 20), None);
    // 边中点手柄：上边 / 左边 / 右边
    assert_eq!(handle_at(&gi, 300, 105, 20), Some((0, Anchor::Top)));
    assert_eq!(handle_at(&gi, 105, 300, 20), Some((0, Anchor::Left)));
    assert_eq!(handle_at(&gi, 495, 250, 20), Some((0, Anchor::Right)));
}

#[test]
fn resize_zone_supports_eight_anchors_with_clamping() {
    let origin = zone(100, 100, 200, 150);
    // 左上角：同时移动左边与上边，右下角固定
    assert_eq!(
        resize_zone(origin, Anchor::TopLeft, 50, 30, 1000, 1000),
        zone(150, 130, 150, 120)
    );
    // 左上越界钳制到 0
    assert_eq!(
        resize_zone(origin, Anchor::TopLeft, -500, -500, 1000, 1000),
        zone(0, 0, 300, 250)
    );
    // 左上向内推超过最小边长（5%）时停在最小尺寸
    assert_eq!(
        resize_zone(origin, Anchor::TopLeft, 5000, 5000, 1000, 1000),
        zone(250, 200, 50, 50)
    );
    // 单边手柄只改对应方向（另一方向位移忽略）
    assert_eq!(
        resize_zone(origin, Anchor::Right, 100, 999, 1000, 1000),
        zone(100, 100, 300, 150)
    );
    assert_eq!(
        resize_zone(origin, Anchor::Top, 999, 50, 1000, 1000),
        zone(100, 150, 200, 100)
    );
    // 左下角：左边与下边同时调整
    assert_eq!(
        resize_zone(origin, Anchor::BottomLeft, -50, 50, 1000, 1000),
        zone(50, 100, 250, 200)
    );
    // 放大不超过参考区域
    assert_eq!(
        resize_zone(origin, Anchor::Right, 5000, 0, 1000, 1000),
        zone(100, 100, 900, 150)
    );
}

#[test]
fn move_and_resize_stay_inside_reference_with_min_span() {
    let origin = zone(100, 100, 200, 150);
    assert_eq!(moved(origin, 50, -25, 1000, 1000), zone(150, 75, 200, 150));
    // 往左上越界钳制到 0
    assert_eq!(moved(origin, -500, -500, 1000, 1000), zone(0, 0, 200, 150));
    // 往右下越界钳制到 ref - 尺寸
    assert_eq!(
        moved(origin, 5000, 5000, 1000, 1000),
        zone(800, 850, 200, 150)
    );
    // 缩小受最小边长限制（5% = 50），放大不超过参考边界
    assert_eq!(
        resize_zone(origin, Anchor::BottomRight, -500, -500, 1000, 1000),
        zone(100, 100, 50, 50)
    );
    assert_eq!(
        resize_zone(origin, Anchor::BottomRight, 5000, 5000, 1000, 1000),
        zone(100, 100, 900, 900)
    );
}

#[test]
fn preview_zones_scale_reference_coords_to_work_area() {
    let gi = info(1920, 1080, &[(0, 0, 960, 1080), (960, 0, 960, 540)]);
    let zones = preview_zones(&gi, 1920, 1080);
    assert_eq!(zones.len(), 2);
    assert_eq!(zones[0].id, 0);
    assert_eq!(
        (
            zones[0].rect.left,
            zones[0].rect.top,
            zones[0].rect.right,
            zones[0].rect.bottom
        ),
        (0, 0, 960, 1080)
    );
    assert_eq!(
        (
            zones[1].rect.left,
            zones[1].rect.top,
            zones[1].rect.right,
            zones[1].rect.bottom
        ),
        (960, 0, 1920, 540)
    );
    // 缩放到一半大小的工作区像素坐标
    let half = preview_zones(&gi, 960, 540);
    assert_eq!((half[1].rect.left, half[1].rect.bottom), (480, 270));
}

#[test]
fn add_centers_quarter_zone_and_remove_keeps_one() {
    let mut gi = info(1000, 800, &[(0, 0, 100, 100)]);
    let index = add_at(&mut gi, 500, 400);
    assert_eq!(index, 1);
    let added = gi.zones[index];
    assert_eq!((added.w, added.h), (250, 200));
    assert_eq!((added.x, added.y), (375, 300));
    // 靠边新增时钳制在参考区域内
    let edge = add_at(&mut gi, 0, 0);
    let edge_zone = gi.zones[edge];
    assert_eq!((edge_zone.x, edge_zone.y), (0, 0));
    // 删除：正常删除；只剩一个分区时拒绝
    assert!(remove(&mut gi, 1));
    assert_eq!(gi.zones.len(), 2);
    assert!(remove(&mut gi, 0));
    assert!(!remove(&mut gi, 0));
    assert_eq!(gi.zones.len(), 1);
    assert!(!remove(&mut gi, 99));
}
