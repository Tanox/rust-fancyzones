//! 离屏像素探针的 GDI 支撑：创建内存 DC + DIB、渲染分区、采样像素。
//! 与真实覆盖层共用 `overlay_render::paint_zones`，因此采样到的颜色
//! 就是屏幕上覆盖层会画出的颜色。

use std::ffi::c_void;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::*;

use crate::fzcore::overlay_render::{paint_zones, ZoneStyle, KEY_COLOR};

/// 离屏画布：32bpp DIB + 兼容 DC。析构时按顺序释放资源。
pub(crate) struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u8,
    width: i32,
    height: i32,
}

impl Canvas {
    /// 创建 `width` × `height` 的离屏画布；失败返回 `None`。
    pub(crate) fn new(width: i32, height: i32) -> Option<Canvas> {
        if width <= 0 || height <= 0 {
            return None;
        }
        // SAFETY: BITMAPINFO 在栈上填好，CreateDIBSection 只写像素指针；失败分支逐个释放已建资源，成功交给 Drop。
        unsafe {
            // 高度取负表示自上而下的 DIB，坐标与屏幕一致，便于按分区矩形采样
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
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
            let bitmap = CreateDIBSection(
                None,
                &mut info as *mut BITMAPINFO,
                DIB_RGB_COLORS,
                &mut bits,
                None,
                0,
            )
            .ok()?;
            if bits.is_null() {
                // 没有像素指针就不能直写像素：释放位图后放弃
                let _ = DeleteObject(bitmap.into());
                return None;
            }
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                let _ = DeleteObject(bitmap.into());
                return None;
            }
            let previous = SelectObject(dc, bitmap.into());
            if previous.is_invalid() {
                // 选不进 DC（句柄无效）：释放已建资源并放弃，避免 Drop 里还原空对象
                let _ = DeleteObject(bitmap.into());
                let _ = DeleteDC(dc);
                return None;
            }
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

    /// 用色键色铺满背景（与真实覆盖层的抠透明底色一致）。
    pub(crate) fn fill_key_color(&self) {
        // SAFETY: rect 是栈上的 RECT（0..width/height），fill_solid 只用它和本画布 DC。
        unsafe {
            let rect = RECT {
                left: 0,
                top: 0,
                right: self.width,
                bottom: self.height,
            };
            crate::draw_util::fill_solid(self.dc, &rect, KEY_COLOR);
        }
    }

    /// 渲染分区底色/边框/编号（高亮索引在 `highlighted` 中）。
    pub(crate) fn paint(&self, zones: &[RECT], highlighted: &[usize], style: &ZoneStyle) {
        paint_zones(self.dc, zones, highlighted, style);
    }

    /// 读取像素颜色（`COLORREF` 序：`0x00BBGGRR`）。
    pub(crate) fn pixel(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        // SAFETY: 下标已按 width/height 校验，bits 指向本画布 DIB 起点，偏移落在 width*height*4 内。
        unsafe {
            let stride = self.width as usize * 4;
            let offset = y as usize * stride + x as usize * 4;
            // 32bpp BI_RGB 的字节序为 B、G、R、X
            let b = *self.bits.add(offset);
            let g = *self.bits.add(offset + 1);
            let r = *self.bits.add(offset + 2);
            Some(u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16))
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: 句柄都由 new() 创建、只在这里释放一次；先还原旧对象再删位图与 DC。
        unsafe {
            let _ = SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
