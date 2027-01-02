//! 面板自绘用到的 GDI 小工具：DrawText 标志组合与文本测量（配色见 `ui_theme`）。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

use crate::w32::{self, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER};

// `w32` 未导出的 DrawText 标志
const DT_CENTER: u32 = 0x0001;
const DT_WORDBREAK: u32 = 0x0010;
const DT_CALCRECT: u32 = 0x0400;
const DT_NOPREFIX: u32 = 0x0800;

// 卡片用到的标志组合：单行左对齐、单行省略、居中、自动换行
pub(crate) const LINE_FLAGS: u32 = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
pub(crate) const VALUE_FLAGS: u32 = LINE_FLAGS | DT_END_ELLIPSIS;
pub(crate) const CENTER_FLAGS: u32 = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
pub(crate) const WRAP_FLAGS: u32 = DT_LEFT | DT_WORDBREAK | DT_NOPREFIX;
const CALC_FLAGS: u32 = DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX;
const CALC_ONE: u32 = DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX;

/// 由左上右下坐标构造矩形。
pub(crate) fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

/// 量文本尺寸：`width` 为 0 时按单行量，否则按该宽度自动换行量多行。
/// # Safety
///
/// `hdc` 必须是调用方持有、尚未释放的设备上下文；`font` 须是有效字体句柄
/// （本函数借用、不删除，换回旧对象的责任在本函数内完成）。
pub(crate) unsafe fn measure(hdc: HDC, font: HFONT, text: &str, width: i32) -> (i32, i32) {
    let mut flags = CALC_ONE;
    if width > 0 {
        flags = CALC_FLAGS;
    }
    let old = SelectObject(hdc, font.into());
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    let mut rc = rect(0, 0, width, 0);
    DrawTextW(hdc, &mut buf, &mut rc, w32::draw_text_format(flags));
    SelectObject(hdc, old);
    (rc.right - rc.left, rc.bottom - rc.top)
}
