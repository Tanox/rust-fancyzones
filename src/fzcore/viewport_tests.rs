//! 跨显示器分区几何单元测试。

use windows::Win32::Foundation::RECT;

use super::union_rects;

#[test]
fn union_covers_side_by_side_and_stacked_monitors() {
    let left = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    let right = RECT {
        left: 1920,
        top: 200,
        right: 4480,
        bottom: 1640,
    };
    let merged = union_rects(&[left, right]).unwrap();
    assert_eq!(merged.left, 0);
    assert_eq!(merged.top, 0);
    assert_eq!(merged.right, 4480);
    assert_eq!(merged.bottom, 1640);

    // 左侧负数坐标（显示器在主屏左边）与单矩形
    let negative = RECT {
        left: -2560,
        top: -360,
        right: 0,
        bottom: 1080,
    };
    let merged = union_rects(&[left, negative]).unwrap();
    assert_eq!((merged.left, merged.top), (-2560, -360));
    assert_eq!((merged.right, merged.bottom), (1920, 1080));
    assert_eq!(union_rects(&[left]), Some(left));
    assert_eq!(union_rects(&[]), None);
}
