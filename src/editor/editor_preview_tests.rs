//! 预览几何单测：等比缩放留黑边、工作区坐标到预览框的线性映射与画布边界。

use windows::Win32::Foundation::RECT;

use crate::fzcore::zones::PixelZone;

use super::{label_px, scaled, work_rect_in};

fn bounds(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn letterboxes_wide_work_area_in_square_box() {
    // 1920×1080 放进 320×240：宽占满 320、高 180，上下各留 30
    let rect = work_rect_in(bounds(0, 0, 320, 240), 1920, 1080);
    assert_eq!(
        (rect.left, rect.top, rect.right, rect.bottom),
        (0, 30, 320, 210)
    );
}

#[test]
fn letterboxes_portrait_work_area_with_side_bars() {
    // 1080×1920（竖屏）放进 400×300：高占满 300，宽 169，左右居中
    let rect = work_rect_in(bounds(0, 0, 400, 300), 1080, 1920);
    assert_eq!(rect.top, 0);
    assert_eq!(rect.bottom, 300);
    assert_eq!(rect.right - rect.left, 169);
    assert_eq!(rect.left, (400 - 169) / 2);
}

#[test]
fn maps_zones_linearly_into_work_rect() {
    let work = bounds(0, 30, 320, 210);
    let zones = vec![
        PixelZone {
            id: 0,
            rect: bounds(0, 0, 960, 540),
        },
        PixelZone {
            id: 1,
            rect: bounds(960, 540, 1920, 1080),
        },
    ];
    let rects = scaled(&zones, work, 1920, 1080);
    assert_eq!(rects[0], bounds(0, 30, 160, 120));
    assert_eq!(rects[1], bounds(160, 120, 320, 210));
}

#[test]
fn shrinks_labels_to_fit_landscape_layout_previewed_portrait() {
    // 3×5 横屏布局缩到竖屏预览：最窄列仅 12px 宽，编号须缩到能放进列内
    let rects = vec![
        bounds(0, 0, 12, 97),
        bounds(0, 97, 12, 194),
        bounds(12, 0, 88, 194),
        bounds(0, 194, 12, 292),
        bounds(12, 194, 50, 292),
        bounds(50, 194, 88, 292),
        bounds(88, 0, 126, 97),
        bounds(88, 97, 126, 194),
        bounds(88, 194, 126, 292),
        bounds(126, 0, 165, 97),
        bounds(126, 97, 165, 194),
        bounds(126, 194, 165, 292),
    ];
    let px = label_px(&rects).expect("窄列仍应能放下单字编号");
    assert!((8..=16).contains(&px));
    // 两位数编号所在列宽 39px，缩后的字号同样放得下
    assert!(px * 62 / 100 * 2 <= 37);
}

#[test]
fn keeps_overlay_label_size_when_zones_are_large() {
    let rects = vec![bounds(0, 0, 150, 100), bounds(150, 0, 300, 100)];
    assert_eq!(label_px(&rects), Some(27));
}

#[test]
fn hides_labels_when_zones_are_too_small() {
    assert_eq!(label_px(&[bounds(0, 0, 5, 5)]), None);
    assert_eq!(label_px(&[]), None);
}
