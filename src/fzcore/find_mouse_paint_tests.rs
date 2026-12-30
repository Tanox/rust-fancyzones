//! `find_mouse_paint` 的纯逻辑单测：临时画布的源像素偏移。
//! 回归背景：`DrawIconEx` 按临时画布自身行距写 DIB，若按本次绘制宽度取源像素，
//! 放大后的指针从第二行起逐行斜切错位（32px 光标 2.4 倍时 77 宽画进 83 宽画布）。

use super::*;

#[test]
fn source_offset_follows_canvas_stride_not_draw_width() {
    // 77 宽画进 83 宽临时画布：第二行起必须按 83×4 的行距取像素
    let stride = 83 * 4;
    assert_eq!(src_offset(0, 0, stride), 0);
    assert_eq!(src_offset(0, 76, stride), 76 * 4);
    assert_eq!(src_offset(1, 0, stride), 83 * 4);
    assert_eq!(src_offset(1, 1, stride), 83 * 4 + 4);
    assert_eq!(src_offset(76, 76, stride), 76 * stride + 76 * 4);
    // 旧写法（行距取绘制宽度 77）会落到错误像素
    assert_ne!(src_offset(1, 0, stride), 77 * 4);
}

#[test]
fn source_offset_matches_stride_when_widths_are_equal() {
    // 倍率落回 1.0 时绘制宽度与画布宽度可能接近，行距公式仍须一致
    let stride = 32 * 4;
    assert_eq!(src_offset(5, 7, stride), (5 * 32 + 7) * 4);
    assert_eq!(src_offset(0, 0, stride), 0);
}

#[test]
fn source_offset_stays_in_bounds_of_scratch_buffer() {
    // 最大倍率下（2.52×32 向上取整 + 2 = 83）读到的最后一个像素必须落在画布字节数之内
    let width = 83usize;
    let height = 83usize;
    let stride = width * 4;
    let last = src_offset(height - 1, width - 1, stride) + 3;
    assert_eq!(last, width * height * 4 - 1);
    // 即便绘制宽度 = 画布宽度（越界兜底分支之外的最大情形）也不越界
    let drawn = 77usize;
    let end = src_offset(drawn - 1, drawn - 1, stride) + 3;
    assert!(end < width * height * 4);
}
