//! 32 位预乘 alpha 画布：自上而下的 DIB + 内存 DC，像素直写。`Drop` 按序还原并释放，
//! 供 `find_mouse_paint` 逐帧合成与 `UpdateLayeredWindow` 呈现使用。

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Graphics::Gdi::*;

/// 画布：`bits` 指向 DIB 像素（BGRA，预乘 alpha，行序自上而下）。
pub(crate) struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u8,
    width: i32,
    height: i32,
}

// 画布只在消息循环（主线程）里使用；放进静态 `Mutex<Option<Session>>` 需要 `Send`。
// SAFETY: 画布持有 GDI 句柄与 DIB 指针，只在创建它的消息循环线程上使用；这里只为满足静态 Mutex 的 Send 约束，不产生跨线程访问。
unsafe impl Send for Canvas {}

impl Canvas {
    /// 创建 `width`×`height` 画布；尺寸非法或创建失败返回 `None`（调用方放弃本次动画）。
    pub(crate) fn new(width: i32, height: i32) -> Option<Canvas> {
        if width <= 0 || height <= 0 {
            return None;
        }
        // SAFETY: BITMAPINFO 在栈上填好，CreateDIBSection 只写像素指针；每个失败分支逐个释放已建资源，成功则交给 Drop。
        unsafe {
            // 高度取负 = 自上而下的 DIB，行序与屏幕一致，便于按窗口坐标直写像素
            let info = BITMAPINFO {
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
            let bitmap = CreateDIBSection(
                None,
                &info as *const BITMAPINFO,
                DIB_RGB_COLORS,
                &mut bits,
                None,
                0,
            )
            .ok()?;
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

    /// 内存 DC（绘制图标与 `UpdateLayeredWindow` 的源 DC）。
    pub(crate) fn dc(&self) -> HDC {
        self.dc
    }

    /// 画布宽度（像素）。
    pub(crate) fn width(&self) -> i32 {
        self.width
    }

    /// 画布高度（像素）。
    pub(crate) fn height(&self) -> i32 {
        self.height
    }

    /// 只读像素（长度 = 宽 × 高 × 4）。
    pub(crate) fn pixels(&self) -> &[u8] {
        // SAFETY: bits 指向本画布 DIB 起点，CreateDIBSection 保证 width*height*4 字节可读，位图活得比 &self 久。
        unsafe { std::slice::from_raw_parts(self.bits, (self.width * self.height * 4) as usize) }
    }

    /// 可写像素（长度 = 宽 × 高 × 4）。
    pub(crate) fn pixels_mut(&mut self) -> &mut [u8] {
        // SAFETY: 同上；&mut self 保证同一时刻没有别的借用者，返回切片不会与 pixels() 并存。
        unsafe {
            std::slice::from_raw_parts_mut(self.bits, (self.width * self.height * 4) as usize)
        }
    }

    /// 清成全透明（全 0 即预乘 alpha 的透明黑）。
    pub(crate) fn clear(&mut self) {
        self.pixels_mut().fill(0);
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: 三个句柄都由 new() 创建且只在这里释放一次；先还原旧对象再删位图与 DC，符合 GDI 顺序要求。
        unsafe {
            let _ = SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
