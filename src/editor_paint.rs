//! 编辑器窗口背景与预览区绘制：分区预览（含间距与编号）与网格选区高亮框。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use super::preview;
use super::ui::Editor;

impl Editor {
    pub(super) fn paint(&self, hdc: HDC) {
        unsafe {
            let mut client = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut client);
            FillRect(hdc, &client, GetSysColorBrush(COLOR_BTNFACE));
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
                    let brush = CreateSolidBrush(preview::BG_COLOR);
                    FillRect(hdc, &self.preview_rect, brush);
                    let _ = DeleteObject(brush.into());
                }
            }
        }
    }
}
