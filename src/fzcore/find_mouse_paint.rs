//! 放大指针的逐帧合成：先铺柔和光晕，再贴 `DrawIconEx` 放大后的指针位图，
//! 最后统一乘整体不透明度。画布按「32 位预乘 alpha」组织（见 `find_mouse_canvas`），
//! 交给 `UpdateLayeredWindow` 后边缘逐像素混合，放大与淡出都不出现锯齿或色键毛边。

use std::ffi::c_void;

use windows::Win32::UI::WindowsAndMessaging::{DrawIconEx, DI_NORMAL, HICON};

use super::anim::Frame;
use super::canvas::Canvas;
use super::geom::{self, Geometry};
use super::icon::Captured;

/// 合成一帧：清屏 → 柔和光晕（可关） → 放大指针 → 整体不透明度。
/// `scratch` 单独承载放大后的指针位图，避免 `DrawIconEx` 覆盖已经画好的光晕。
pub(crate) fn compose(
    canvas: &mut Canvas,
    scratch: &mut Canvas,
    icon: &Captured,
    geo: &Geometry,
    frame: Frame,
    glow: bool,
) {
    canvas.clear();
    let place = geom::placement(
        geo,
        (icon.width, icon.height),
        (icon.hot_x, icon.hot_y),
        frame.scale,
    );
    if glow {
        let center = (
            place.x as f32 + place.width as f32 / 2.0,
            place.y as f32 + place.height as f32 / 2.0,
        );
        paint_halo(canvas, center, geom::halo_radius(place.width, place.height));
    }
    blit_icon(canvas, scratch, icon, &place);
    apply_opacity(canvas, frame.alpha);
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

/// 把 `DrawIconEx` 放大绘制的指针贴到画布上：先画进临时画布再自行 over 合成，
/// 这样指针自带的透明区域不会擦掉背后的光晕。
fn blit_icon(canvas: &mut Canvas, scratch: &mut Canvas, icon: &Captured, place: &geom::Placement) {
    let (w, h) = (place.width.max(1), place.height.max(1));
    if w > scratch.width() || h > scratch.height() {
        // 兜底：临时画布按最大倍率预留，正常不会越界
        return;
    }
    scratch.clear();
    unsafe {
        let _ = DrawIconEx(
            scratch.dc(),
            0,
            0,
            HICON(icon.handle() as *mut c_void),
            w,
            h,
            0,
            None,
            DI_NORMAL,
        );
    }
    let (cw, ch) = (canvas.width(), canvas.height());
    // DrawIconEx 按「临时画布自身的行距」写入 DIB，而本次绘制宽度 `w` 通常小于临时画布宽度
    // （临时画布按最大倍率预留），所以源像素必须按画布宽度换算行距，否则每行都会累进错位。
    let stride = scratch.width() as usize * 4;
    let src = scratch.pixels();
    let out = canvas.pixels_mut();
    for row in 0..h {
        let dy = place.y + row;
        if dy < 0 || dy >= ch {
            continue;
        }
        for col in 0..w {
            let dx = place.x + col;
            if dx < 0 || dx >= cw {
                continue;
            }
            let si = src_offset(row as usize, col as usize, stride);
            let px = fixup_alpha(src[si], src[si + 1], src[si + 2], src[si + 3]);
            let di = (dy as usize * cw as usize + dx as usize) * 4;
            over(&mut out[di..di + 4], px);
        }
    }
}

/// 源像素在临时画布里的字节偏移：`stride` 为画布行距（= 画布宽 × 4），不是本次绘制宽度。
fn src_offset(row: usize, col: usize, stride: usize) -> usize {
    row * stride + col * 4
}

/// GDI 画进 32 位 DIB 时不写 alpha：已绘制像素（RGB 非零）但 alpha 仍为 0 时按不透明处理
/// （兼容没有 alpha 通道的旧式光标）；带 alpha 的现代光标 GDI 已给出预乘结果，原样保留。
fn fixup_alpha(b: u8, g: u8, r: u8, a: u8) -> [u8; 4] {
    if a == 0 && (b | g | r) != 0 {
        [b, g, r, 255]
    } else {
        [b, g, r, a]
    }
}

/// 预乘 alpha 的 over 合成：`dst = src + dst × (1 - src_a)`。
fn over(dst: &mut [u8], src: [u8; 4]) {
    let sa = u32::from(src[3]);
    if sa == 0 {
        return;
    }
    let keep = 255 - sa;
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        let blended = u32::from(*s) + u32::from(*d) * keep / 255;
        *d = blended.min(255) as u8;
    }
}

/// 整体淡出：预乘 alpha 下四个通道同乘一个系数即等比衰减，不产生色偏。
fn apply_opacity(canvas: &mut Canvas, alpha: f32) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha >= 0.999 {
        return;
    }
    let k = (alpha * 255.0).round() as u32;
    for px in canvas.pixels_mut().as_chunks_mut::<4>().0 {
        for c in px.iter_mut() {
            *c = (u32::from(*c) * k / 255) as u8;
        }
    }
}

#[cfg(test)]
#[path = "find_mouse_paint_tests.rs"]
mod tests;
