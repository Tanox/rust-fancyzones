//! 放大指针的逐帧合成：先铺柔和光晕，再用 CPU 双三次重采样把当前光标源图按倍率
//! 高质量放大并 over 到画布上，最后统一乘整体不透明度。画布按「32 位预乘 alpha」组织
//! （见 `find_mouse_canvas`），交给 `UpdateLayeredWindow` 后边缘逐像素混合，
//! 放大与淡出都没有锯齿或色键毛边。

use super::anim::Frame;
use super::canvas::Canvas;
use super::geom::{self, Geometry};
use super::icon::SourceImage;
use super::scale::{self, Source};

/// 合成一帧：清屏 → 柔和光晕（可关） → 重采样放大指针 → 整体不透明度。
/// `row` 为跨帧复用的重采样中间缓冲（避免每帧重复分配）。
pub(crate) fn compose(
    canvas: &mut Canvas,
    src: &SourceImage,
    geo: &Geometry,
    frame: Frame,
    glow: bool,
    row: &mut Vec<[f32; 4]>,
) {
    canvas.clear();
    let place = geom::placement(
        geo,
        (src.width, src.height),
        (src.hot_x, src.hot_y),
        frame.scale,
    );
    if glow {
        let center = (
            place.x as f32 + place.width as f32 / 2.0,
            place.y as f32 + place.height as f32 / 2.0,
        );
        paint_halo(canvas, center, geom::halo_radius(place.width, place.height));
    }
    // 指针 over 在光晕之上：重采样只写源图覆盖区，透明处保留底层光晕
    let source = Source {
        pixels: &src.pixels,
        width: src.width,
        height: src.height,
    };
    let size = (canvas.width(), canvas.height());
    scale::resample_over_with(
        &source,
        (src.hot_x, src.hot_y),
        (geo.anchor_x, geo.anchor_y),
        frame.scale,
        canvas.pixels_mut(),
        size,
        row,
    );
    apply_opacity(canvas.pixels_mut(), frame.alpha);
}

/// 以 `center` 为圆心画径向光晕：超出半径的像素保持清屏后的透明，直接跳过。
fn paint_halo(canvas: &mut Canvas, center: (f32, f32), radius: f32) {
    if radius <= 0.0 {
        return;
    }
    let (cw, ch) = (canvas.width(), canvas.height());
    let pixels = canvas.pixels_mut();
    for y in 0..ch {
        let dy = y as f32 + 0.5 - center.1;
        for x in 0..cw {
            let dx = x as f32 + 0.5 - center.0;
            let t = (dx * dx + dy * dy).sqrt() / radius;
            if t >= 1.0 {
                continue;
            }
            let px = geom::halo_pixel(t);
            let offset = (y as usize * cw as usize + x as usize) * 4;
            pixels[offset..offset + 4].copy_from_slice(&px);
        }
    }
}

/// 整体淡出：预乘 alpha 下四个通道同乘一个系数即等比衰减，不产生色偏。
/// 四通道同比例缩放后仍满足 `RGB ≤ A`，不会破坏预乘合法性。
pub(crate) fn apply_opacity(pixels: &mut [u8], alpha: f32) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha >= 0.999 {
        return;
    }
    let k = (alpha * 255.0).round() as u32;
    for px in pixels.as_chunks_mut::<4>().0 {
        for c in px.iter_mut() {
            *c = (u32::from(*c) * k / 255) as u8;
        }
    }
}

#[cfg(test)]
#[path = "find_mouse_paint_tests.rs"]
mod tests;
