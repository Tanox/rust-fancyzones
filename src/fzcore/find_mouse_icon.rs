//! 光标取图：`GetCursorInfo` 读当前系统光标，`CopyIcon` 复制一份由本模块负责销毁，
//! `GetIconInfo` 读像素尺寸与热点；系统光标不可见或取不到时回退系统箭头 `IDC_ARROW`。

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Graphics::Gdi::{DeleteObject, GetObjectW, BITMAP, HBITMAP, HGDIOBJ};
use windows::Win32::UI::WindowsAndMessaging::{
    CopyIcon, DestroyIcon, GetCursorInfo, GetIconInfo, LoadCursorW, CURSORINFO, CURSOR_SHOWING,
    HICON, ICONINFO, IDC_ARROW,
};

/// 目标光标副本：`raw` 为 `HICON`，`owned` 为真时由 `Drop` 负责 `DestroyIcon`。
pub(crate) struct Captured {
    raw: isize,
    owned: bool,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) hot_x: i32,
    pub(crate) hot_y: i32,
}

impl Captured {
    /// 绘制用原始句柄（传给 `DrawIconEx`）。
    pub(crate) fn handle(&self) -> isize {
        self.raw
    }
}

impl Drop for Captured {
    fn drop(&mut self) {
        if self.owned && self.raw != 0 {
            unsafe {
                let _ = DestroyIcon(HICON(self.raw as *mut c_void));
            }
        }
    }
}

/// 抓取当前系统光标（返回副本，绘制途中系统光标被应用替换也不受影响）。
pub(crate) fn capture() -> Option<Captured> {
    unsafe {
        let cursor = current_cursor()?;
        // 复制一份：会话持有副本句柄，绘制途中原光标可能被销毁；复制失败时退而借用原句柄（不负责销毁）
        let (raw, owned) = match CopyIcon(cursor) {
            Ok(copy) if !copy.0.is_null() => (copy.0 as isize, true),
            _ => (cursor.0 as isize, false),
        };
        let icon = HICON(raw as *mut c_void);
        let (width, height, hot_x, hot_y) = metrics(icon).unwrap_or((32, 32, 0, 0));
        let width = width.max(1);
        let height = height.max(1);
        Some(Captured {
            raw,
            owned,
            width,
            height,
            hot_x: hot_x.clamp(0, width),
            hot_y: hot_y.clamp(0, height),
        })
    }
}

/// 当前光标：可见时取系统光标，否则回退系统箭头（光标隐藏/权限受限时不至于没图可画）。
unsafe fn current_cursor() -> Option<HICON> {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    let visible = GetCursorInfo(&mut info).is_ok()
        && (info.flags.0 & CURSOR_SHOWING.0) != 0
        && !info.hCursor.0.is_null();
    if visible {
        // HCURSOR 与 HICON 同为句柄位模式，按位同型转换即可（不复制、不销毁原光标）
        return Some(HICON(info.hCursor.0));
    }
    let arrow = LoadCursorW(None, IDC_ARROW).ok()?;
    Some(HICON(arrow.0))
}

/// 读图标的像素尺寸与热点；`GetIconInfo` 返回的两张位图用完立即释放，避免 GDI 句柄泄漏。
unsafe fn metrics(icon: HICON) -> Option<(i32, i32, i32, i32)> {
    let mut info = ICONINFO::default();
    if GetIconInfo(icon, &mut info).is_err() {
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
