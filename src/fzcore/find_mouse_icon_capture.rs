//! 系统标准光标的 GDI 读取与像素拷出：`LoadCursorW` / `GetIconInfo` / `DrawIconEx` 的薄封装。
//! 由 `find_mouse_icon::preload` 在隐藏系统光标之前调用；位图句柄用完立即释放，不留 GDI 泄漏。

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Graphics::Gdi::{DeleteObject, GetObjectW, BITMAP, HBITMAP, HGDIOBJ};
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetIconInfo, LoadCursorW, DI_NORMAL, HICON, ICONINFO,
};

use super::super::canvas::Canvas;
use super::SourceImage;

/// 取尺寸/热点；加载或读取失败时回落 32×32 零热点，保证槽位下标不缩位。
pub(super) fn metrics_or_default(raw: isize) -> (i32, i32, i32, i32) {
    const FALLBACK: (i32, i32, i32, i32) = (32, 32, 0, 0);
    if raw == 0 {
        return FALLBACK;
    }
    // SAFETY: raw 非 0（上面已排除），是一枚图标句柄，metrics_of 只读它。
    unsafe { metrics_of(raw) }.unwrap_or(FALLBACK)
}

/// 加载系统标准光标（共享句柄）；失败返回 0。
///
/// # Safety
/// `id` 必须是系统标准光标 ID（`OCR_*`），会被当作 `MAKEINTRESOURCE` 的字符串指针直接传下去。
///
/// # Safety
/// id 必须是系统标准光标 ID（OCR_*），会被当作 MAKEINTRESOURCE 的字符串指针直接传下去。
pub(super) unsafe fn load(id: u32) -> isize {
    match LoadCursorW(None, PCWSTR(id as usize as *const u16)) {
        Ok(cursor) => cursor.0 as isize,
        Err(_) => 0,
    }
}

/// 把一种光标 1:1 绘进临时画布并拷成紧凑像素；句柄无效、尺寸过大或绘制失败返回 `None`。
///
/// # Safety
/// `raw` 必须是有效 `HICON` 原始值（0 会被拒绝）；`scratch` 由调用方独占借用，绘制只写它自己的 DC。
pub(super) unsafe fn capture(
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
pub(super) fn compact_pixels(canvas: &[u8], canvas_width: i32, w: i32, h: i32) -> Vec<u8> {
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
pub(super) fn fixup_alpha(b: u8, g: u8, r: u8, a: u8) -> [u8; 4] {
    if a == 0 && (b | g | r) != 0 {
        [b, g, r, 255]
    } else {
        [b, g, r, a]
    }
}

/// 读图标的像素尺寸与热点；`GetIconInfo` 返回的两张位图用完立即释放，避免 GDI 句柄泄漏。
/// # Safety
/// `raw` 必须是有效 `HICON` 原始值（0 由调用方过滤）；不接管句柄所有权。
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

/// # Safety
/// `bitmap` 必须是 `GetIconInfo` 给出、尚未删除的位图句柄（只读查询，不释放）。
unsafe fn bitmap_size(bitmap: HBITMAP) -> Option<(i32, i32)> {
    let mut bm = BITMAP::default();
    let out = &mut bm as *mut BITMAP as *mut c_void;
    let got = GetObjectW(HGDIOBJ(bitmap.0), size_of::<BITMAP>() as i32, Some(out));
    (got > 0).then_some((bm.bmWidth, bm.bmHeight))
}
