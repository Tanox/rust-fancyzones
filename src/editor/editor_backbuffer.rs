//! 编辑器预览区的离屏双缓冲：内存 DC + 兼容位图，整帧画完再一次性 `BitBlt` 上屏。
//!
//! 逐笔往窗口 DC 画会露出中间态（先背景、再分区、最后边框），拖动时每帧都在闪；
//! 缓存一份与客户区同尺寸的位图，帧内所有绘制都落在离屏位图上，只有最后一步上屏，
//! 画面因此没有半旧半新的过渡帧。位图随客户区尺寸变化（含 DPI 缩放后的重排）重建。

use windows::Win32::Graphics::Gdi::*;

/// 离屏双缓冲：持有内存 DC 与其选入的位图，尺寸变化时销毁重建，`Drop` 释放 GDI 资源。
pub(crate) struct BackBuffer {
    mem: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    width: i32,
    height: i32,
}

impl BackBuffer {
    /// 空缓冲：位图在首次 `acquire` 时按实际客户区尺寸创建，避免窗口还没尺寸时白分配。
    pub(crate) fn new() -> Self {
        Self {
            mem: HDC::default(),
            bmp: HBITMAP::default(),
            old: HGDIOBJ::default(),
            width: 0,
            height: 0,
        }
    }

    /// 取与 `w`×`h` 配套的内存 DC；尺寸不变则复用，变化则重建（旧位图先释放，避免越界绘制与泄漏）。
    /// 返回 `None` 表示 GDI 资源创建失败，调用方应退回直接绘制窗口 DC。
    pub(crate) fn acquire(&mut self, ref_dc: HDC, w: i32, h: i32) -> Option<HDC> {
        let (w, h) = (w.max(1), h.max(1));
        if !self.mem.0.is_null() && self.width == w && self.height == h {
            return Some(self.mem);
        }
        self.release();
        if self.create(ref_dc, w, h) {
            Some(self.mem)
        } else {
            self.release();
            None
        }
    }

    /// 当前位图的像素尺寸（未分配时为 0×0）。
    #[cfg(test)]
    pub(crate) fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// 按参考 DC 建内存 DC 与兼容位图，并把位图选进内存 DC。
    fn create(&mut self, ref_dc: HDC, w: i32, h: i32) -> bool {
        // SAFETY: 以调用方的 `ref_dc` 为参考建内存 DC 与兼容位图，两个句柄都记进本结构体；
        // 任一步失败返回 false，已建的句柄由 `release` 兜底。
        unsafe {
            let mem = CreateCompatibleDC(Some(ref_dc));
            if mem.0.is_null() {
                return false;
            }
            let bmp = CreateCompatibleBitmap(ref_dc, w, h);
            if bmp.0.is_null() {
                let _ = DeleteDC(mem);
                return false;
            }
            let old = SelectObject(mem, bmp.into());
            self.mem = mem;
            self.bmp = bmp;
            self.old = old;
            self.width = w;
            self.height = h;
            true
        }
    }

    /// 释放位图与内存 DC：先把原位图选回内存 DC 才能删掉自建位图，否则 GDI 拒绝删除造成泄漏。
    pub(crate) fn release(&mut self) {
        // SAFETY: 先把原位图选回内存 DC，再删自建位图与 DC，顺序错了 GDI 会拒绝删造成泄漏；
        // 每个句柄只删一次，删完置空以便重复调用安全。
        unsafe {
            if !self.mem.0.is_null() {
                if !self.bmp.0.is_null() {
                    let _ = SelectObject(self.mem, self.old);
                }
                let _ = DeleteDC(self.mem);
            }
            if !self.bmp.0.is_null() {
                let _ = DeleteObject(self.bmp.into());
            }
        }
        self.mem = HDC::default();
        self.bmp = HBITMAP::default();
        self.old = HGDIOBJ::default();
        self.width = 0;
        self.height = 0;
    }
}

impl Default for BackBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for BackBuffer {
    /// 窗口销毁（`Editor` 从 `GWLP_USERDATA` 取回并 drop）时随结构体一起释放 GDI 资源。
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(test)]
#[path = "editor_backbuffer_tests.rs"]
mod tests;
