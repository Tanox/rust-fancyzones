//! 预览几何单测：等比缩放留黑边、工作区坐标到预览框的线性映射与画布边界。

use windows::Win32::Foundation::RECT;

use crate::fzcore::zones::PixelZone;

use super::{scaled, work_rect_in};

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
