//! 16 种系统标准光标的原始源图预加载：在隐藏系统光标之前用 `LoadCursorW` 取共享句柄，
//! `GetIconInfo` 读尺寸与热点，`DrawIconEx` 1:1 绘进 32 位 DIB 后拷出紧凑的预乘 BGRA 像素。
//! 隐藏期间系统光标已被替换成全透明替身，源图只能提前取好；会话按槽位取用做 CPU 重采样。

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Graphics::Gdi::{DeleteObject, GetObjectW, BITMAP, HBITMAP, HGDIOBJ};
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetIconInfo, LoadCursorW, DI_NORMAL, HICON, ICONINFO,
};

use super::canvas::Canvas;
use super::cursor_ids::{ARROW_SLOT, CURSOR_IDS};

/// 一种光标的原始源图：紧凑 BGRA 预乘 alpha（行距 = `width × 4`）。
pub(crate) struct SourceImage {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) hot_x: i32,
    pub(crate) hot_y: i32,
    pub(crate) pixels: Vec<u8>,
}

impl SourceImage {
    /// 复制一份同内容源图（个别槽位取图失败时用箭头兜底，槽位下标不缩位）。
    fn duplicate(&self) -> SourceImage {
        SourceImage {
            width: self.width,
            height: self.height,
            hot_x: self.hot_x,
            hot_y: self.hot_y,
            pixels: self.pixels.clone(),
        }
    }
}

/// 16 种光标的源图集合（下标 = 槽位号，长度恒为 `CURSOR_IDS.len()`）。
pub(crate) struct Sources {
    images: Vec<SourceImage>,
    handles: Vec<isize>,
}

impl Sources {
    /// 槽位对应的源图（越界返回 `None`）。
    pub(crate) fn image(&self, slot: usize) -> Option<&SourceImage> {
        self.images.get(slot)
    }

    /// 源图数量（恒为槽位表长度，供形状切换校验）。
    pub(crate) fn count(&self) -> usize {
        self.images.len()
    }

    /// 尚未隐藏时按共享句柄反查槽位（`GetCursorInfo` 给的正是系统光标的共享句柄）。
    pub(crate) fn slot_of_handle(&self, raw: isize) -> Option<usize> {
        (raw != 0)
            .then(|| self.handles.iter().position(|h| *h == raw))
            .flatten()
    }
}

/// 预加载全部 16 种系统光标：须在隐藏系统光标之前调用。
/// 箭头槽取图失败视为整体失败（没有兜底源图）；个别其它槽位失败时用箭头图占位，槽位下标不缩位。
pub(crate) fn preload() -> Option<Sources> {
    unsafe {
        let handles: Vec<isize> = CURSOR_IDS.iter().map(|id| load(*id)).collect();
        let metrics: Vec<(i32, i32, i32, i32)> =
            handles.iter().map(|raw| metrics_or_default(*raw)).collect();
        let max_w = metrics.iter().map(|m| m.0).max().unwrap_or(32).max(1);
        let max_h = metrics.iter().map(|m| m.1).max().unwrap_or(32).max(1);
        let mut scratch = Canvas::new(max_w, max_h)?;
        let mut captured: Vec<Option<SourceImage>> = Vec::with_capacity(CURSOR_IDS.len());
        for (raw, m) in handles.iter().zip(metrics.iter()) {
            captured.push(capture(*raw, *m, &mut scratch));
        }
        let arrow = captured[ARROW_SLOT].take()?;
        let mut images = Vec::with_capacity(CURSOR_IDS.len());
        images.push(arrow);
        for slot in 1..CURSOR_IDS.len() {
            let image = match captured[slot].take() {
                Some(img) => img,
                None => images[ARROW_SLOT].duplicate(),
            };
            images.push(image);
        }
        Some(Sources { images, handles })
    }
}

/// 取尺寸/热点；加载或读取失败时回落 32×32 零热点，保证槽位下标不缩位。
fn metrics_or_default(raw: isize) -> (i32, i32, i32, i32) {
    const FALLBACK: (i32, i32, i32, i32) = (32, 32, 0, 0);
    if raw == 0 {
        return FALLBACK;
    }
    unsafe { metrics_of(raw) }.unwrap_or(FALLBACK)
}

/// 加载系统标准光标（共享句柄）；失败返回 0。
unsafe fn load(id: u32) -> isize {
    match LoadCursorW(None, PCWSTR(id as usize as *const u16)) {
        Ok(cursor) => cursor.0 as isize,
        Err(_) => 0,
    }
}

/// 把一种光标 1:1 绘进临时画布并拷成紧凑像素；句柄无效、尺寸过大或绘制失败返回 `None`。
unsafe fn capture(
    raw: isize,
    metrics: (i32, i32, i32, i32),
    scratch: &mut Canvas,
) -> Option<SourceImage> {
    let (w, h) = (metrics.0.max(1), metrics.1.max(1));
    if raw == 0 || w > scratch.width() || h > scratch.height() {
        return None;
    }
    scratch.clear();
    // 1:1 绘进 32 位预乘 DIB：放大交给 CPU 双三次重采样，避免 GDI 近邻放大的锯齿
    DrawIconEx(
        scratch.dc(),
        0,
        0,
        HICON(raw as *mut c_void),
        w,
        h,
        0,
        None,
        DI_NORMAL,
    )
    .ok()?;
    let pixels = compact_pixels(scratch.pixels(), scratch.width(), w, h);
    if pixels.is_empty() {
        return None;
    }
    Some(SourceImage {
        width: w,
        height: h,
        hot_x: metrics.2.clamp(0, w),
        hot_y: metrics.3.clamp(0, h),
        pixels,
    })
}

/// 从画布像素左上角拷出 `w × h` 的紧凑 BGRA，并按 `fixup_alpha` 修正旧式无 alpha 光标。
/// 缓冲不足或尺寸非法返回空表（调用方视为取图失败）。
fn compact_pixels(canvas: &[u8], canvas_width: i32, w: i32, h: i32) -> Vec<u8> {
    if w <= 0 || h <= 0 || canvas_width < w {
        return Vec::new();
    }
    let stride = canvas_width as usize * 4;
    let (wu, hu) = (w as usize, h as usize);
    if canvas.len() < (hu - 1) * stride + wu * 4 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(wu * hu * 4);
    for row in 0..hu {
        let start = row * stride;
        for col in 0..wu {
            let at = start + col * 4;
            let px = fixup_alpha(canvas[at], canvas[at + 1], canvas[at + 2], canvas[at + 3]);
            out.extend_from_slice(&px);
        }
    }
    out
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

/// 读图标的像素尺寸与热点；`GetIconInfo` 返回的两张位图用完立即释放，避免 GDI 句柄泄漏。
unsafe fn metrics_of(raw: isize) -> Option<(i32, i32, i32, i32)> {
    let mut info = ICONINFO::default();
    if GetIconInfo(HICON(raw as *mut c_void), &mut info).is_err() {
        return None;
    }
    let mut size = if info.hbmColor.is_invalid() {
        None
    } else {
        bitmap_size(info.hbmColor)
    };
    if size.is_none() && !info.hbmMask.is_invalid() {
        // 单色光标的掩码是「AND + XOR」上下两半，高度要折半
        size = bitmap_size(info.hbmMask).map(|(w, h)| (w, h / 2));
    }
    if !info.hbmColor.is_invalid() {
        let _ = DeleteObject(info.hbmColor.into());
    }
    if !info.hbmMask.is_invalid() {
        let _ = DeleteObject(info.hbmMask.into());
    }
    let (w, h) = size?;
    Some((w, h, info.xHotspot as i32, info.yHotspot as i32))
}

unsafe fn bitmap_size(bitmap: HBITMAP) -> Option<(i32, i32)> {
    let mut bm = BITMAP::default();
    let out = &mut bm as *mut BITMAP as *mut c_void;
    let got = GetObjectW(HGDIOBJ(bitmap.0), size_of::<BITMAP>() as i32, Some(out));
    (got > 0).then_some((bm.bmWidth, bm.bmHeight))
}

#[cfg(test)]
#[path = "find_mouse_icon_tests.rs"]
mod tests;
