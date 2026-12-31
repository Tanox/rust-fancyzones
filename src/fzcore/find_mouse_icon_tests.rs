//! `find_mouse_icon` 的纯逻辑单测：按画布行距拷出紧凑像素与无 alpha 旧式光标的透明度修正。

use super::capture::{compact_pixels, fixup_alpha};

#[test]
fn compact_pixels_uses_canvas_stride_not_target_width() {
    // 5 宽画布只取左上 3×2：第二行必须按 5×4 行距取像素，不能按目标宽 3×4
    let mut canvas = vec![0u8; 5 * 3 * 4];
    for (i, px) in canvas.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        px.copy_from_slice(&[i as u8, 0, 0, 200]);
    }
    let out = compact_pixels(&canvas, 5, 3, 2);
    assert_eq!(out.len(), 3 * 2 * 4);
    // 第一行取源像素 0/1/2
    assert_eq!(&out[0..4], &[0, 0, 0, 200]);
    assert_eq!(&out[8..12], &[2, 0, 0, 200]);
    // 第二行取源像素 5/6/7（跳过画布第 3、4 列）
    assert_eq!(&out[12..16], &[5, 0, 0, 200]);
    assert_eq!(&out[20..24], &[7, 0, 0, 200]);
}

#[test]
fn compact_pixels_when_widths_are_equal_keeps_every_pixel() {
    let canvas: Vec<u8> = (0..16u8).flat_map(|v| [v, v, v, 255]).collect();
    let out = compact_pixels(&canvas, 4, 4, 4);
    assert_eq!(out, canvas);
}

#[test]
fn compact_pixels_rejects_insufficient_or_invalid_buffers() {
    let small = vec![0u8; 8];
    assert!(compact_pixels(&small, 4, 4, 4).is_empty());
    assert!(compact_pixels(&small, 4, 0, 4).is_empty());
    assert!(compact_pixels(&small, 4, 4, -1).is_empty());
    // 取图宽度大于画布宽度：行距换算会读到错位数据，直接拒绝
    let canvas = vec![0u8; 4 * 4 * 4];
    assert!(compact_pixels(&canvas, 4, 5, 1).is_empty());
}

#[test]
fn fixup_alpha_makes_legacy_gdi_pixels_opaque() {
    // GDI 画进 32 位 DIB 不写 alpha：有颜色但 alpha=0 的旧式光标按不透明处理
    assert_eq!(fixup_alpha(10, 20, 30, 0), [10, 20, 30, 255]);
    assert_eq!(fixup_alpha(0, 0, 1, 0), [0, 0, 1, 255]);
    // 现代光标自带预乘 alpha：原样保留（含完全透明像素）
    assert_eq!(fixup_alpha(10, 20, 30, 128), [10, 20, 30, 128]);
    assert_eq!(fixup_alpha(0, 0, 0, 0), [0, 0, 0, 0]);
}
