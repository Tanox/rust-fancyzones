//! 放大指针的逐帧合成与画布：自建 32 位自上而下 DIB，先铺柔和光晕，
//! 再贴 `DrawIconEx` 放大后的指针位图，最后统一乘整体不透明度。
//! 画布按「32 位预乘 alpha」组织，交给 `UpdateLayeredWindow`（见 `find_mouse_win`）后
//! 边缘逐像素混合，放大与淡出都不出现锯齿或色键毛边。

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{DrawIconEx, DI_NORMAL, HICON};

use super::anim::Frame;
use super::geom::{self, Geometry};
use super::icon::Captured;

/// 32 位预乘 alpha 的 DIB 画布 + 内存 DC；`Drop` 按序还原并释放。
pub(crate) struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u8,
    width: i32,
    height: i32,
}

// 画布只在消息循环（主线程）里使用；放进静态 `Mutex<Option<Session>>` 需要 `Send`。
unsafe impl Send for Canvas {}

impl Canvas {
    /// 创建 `width`×`height` 画布；尺寸非法或创建失败返回 `None`。
    pub(crate) fn new(width: i32, height: i32) -> Option<Canvas> {
        if width <= 0 || height <= 0 {
            return None;
        }
        unsafe {
            // 高度取负 = 自上而下的 DIB，行序与屏幕一致，便于按窗口坐标直接写像素
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                bmiColors: [RGBQUAD::default()],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap =
                CreateDIBSection(None, &mut info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            if bits.is_null() {
                let _ = DeleteObject(bitmap.into());
                return None;
            }
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                let _ = DeleteObject(bitmap.into());
                return None;
            }
            let previous = SelectObject(dc, bitmap.into());
            Some(Canvas {
                dc,
                bitmap,
                previous,
                bits: bits as *mut u8,
                width,
                height,
            })
        }
    }

    /// 内存 DC（绘制图标与 `UpdateLayeredWindow` 的源 DC）。
    pub(crate) fn dc(&self) -> HDC {
        self.dc
    }

    /// 画布像素（BGRA 预乘 alpha，长度 = 宽 × 高 × 4）。
    fn pixels(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.bits, (self.width * self.height * 4) as usize) }
    }

    fn pixels_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height * 4) as usize) }
    }

    /// 清成全透明（全 0 即预乘 alpha 的透明黑）。
    fn clear(&mut self) {
        self.pixels_mut().fill(0);
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            let _ = SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// 合成一帧：清屏 → 柔和光晕 → 放大指针 → 整体不透明度。
/// `scratch` 单独承载放大后的指针位图，避免 `DrawIconEx` 覆盖已经画好的光晕。
pub(crate) fn compose(
    canvas: &mut Canvas,
    scratch: &mut Canvas,
    icon: &Captured,
    geo: &Geometry,
    frame: Frame,
) {
    canvas.clear();
    let place = geom::placement(
        geo,
        (icon.width, icon.height),
        (icon.hot_x, icon.hot_y),
        frame.scale,
    );
    let center = (
        place.x as f32 + place.width as f32 / 2.0,
        place.y as f32 + place.height as f32 / 2.0,
    );
    paint_halo(canvas, center, geom::halo_radius(place.width, place.height));
    blit_icon(canvas, scratch, icon, &place);
    apply_opacity(canvas, frame.alpha);
}

/// 以 `center` 为圆心画径向光晕：超出半径的像素已被清屏为透明，直接跳过。
fn paint_halo(canvas: &mut Canvas, center: (f32, f32), radius: f32) {
    if radius <= 0.0 {
        return;
    }
    let (cw, ch) = (canvas.width, canvas.height);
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
    if w > scratch.width || h > scratch.height {
        // 兜底：临时画布按最大倍率预留，正常不会越界
        return;
    }
    scratch.clear();
    unsafe {
        let _ = DrawIconEx(
            scratch.dc,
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
    let (cw, ch) = (canvas.width, canvas.height);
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
            let si = (row as usize * w as usize + col as usize) * 4;
            let px = fixup_alpha(src[si], src[si + 1], src[si + 2], src[si + 3]);
            let di = (dy as usize * cw as usize + dx as usize) * 4;
            over(&mut out[di..di + 4], px);
        }
    }
}

/// GDI 画进 32 位 DIB 时不写 alpha：已绘制像素（RGB 非零）但 alpha 仍为 0 时按不透明处理
/// （兼容无 alpha 通道的旧式光标）；带 alpha 的现代光标 GDI 已给出预乘结果，原样保留。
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
    for px in canvas.pixels_mut().chunks_exact_mut(4) {
        for c in px.iter_mut() {
            *c = (u32::from(*c) * k / 255) as u8;
        }
    }
}
