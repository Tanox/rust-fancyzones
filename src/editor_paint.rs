//! 编辑器整帧绘制与刷新：底色 + 预览区（分区预览、选区高亮）在离屏位图上画完再一次性上屏。
//! 离屏缓冲见 `editor_backbuffer.rs`；分区几何与配色见 `editor_preview.rs`。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use super::preview;
use super::ui::Editor;

impl Editor {
    /// 双缓冲绘制整帧：背景与预览都画在离屏位图上，最后一步 `BitBlt` 拷到窗口 DC。
    /// 位图不可用时退回直接绘制（画面正确，只是恢复逐笔上屏）。
    pub(super) fn paint(&mut self, hdc: HDC) {
        let mut client = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut client);
        }
        let (w, h) = (client.right, client.bottom);
        if w <= 0 || h <= 0 {
            return;
        }
        match self.buffer.acquire(hdc, w, h) {
            Some(mem) => unsafe {
                self.draw_frame(mem, &client);
                // 一帧内容已完整落在位图上，一次拷完：不会出现半旧半新的过渡画面
                let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
            },
            None => self.draw_frame(hdc, &client),
        }
    }

    /// 一帧的全部内容（窗口 DC 与离屏位图共用同一套绘制代码，客户区尺寸相同即像素一致）。
    fn draw_frame(&self, hdc: HDC, client: &RECT) {
        unsafe {
            FillRect(hdc, client, GetSysColorBrush(COLOR_BTNFACE));
        }
        match self.selected.and_then(|index| self.layouts.get(index)) {
            Some(layout) => preview::paint(
                hdc,
                self.preview_rect,
                layout,
                &self.target,
                &self.style,
                self.selection_rect(),
            ),
            None => {
                let brush = unsafe { CreateSolidBrush(preview::BG_COLOR) };
                unsafe {
                    FillRect(hdc, &self.preview_rect, brush);
                    let _ = DeleteObject(brush.into());
                }
            }
        }
    }

    /// 只失效预览区并立刻重绘（拖拽分区、拖动网格边线、切换选中布局）：
    /// 不擦底色（`erase = false`），其余区域像素未变就不动，避免整窗闪一下。
    pub(super) fn redraw_preview(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), Some(&self.preview_rect), false);
            let _ = UpdateWindow(self.hwnd);
        }
    }

    /// 整窗失效并立刻重绘（窗口尺寸变化等整体版面改变时）；同样不擦底色，靠离屏整帧覆盖。
    pub(super) fn redraw_all(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
            let _ = UpdateWindow(self.hwnd);
        }
    }
}
