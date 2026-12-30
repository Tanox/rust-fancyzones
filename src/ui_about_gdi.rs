//! 关于页自绘卡片的 GDI 小工具：DrawText 标志组合、文本测量/绘制与圆角矩形。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

use crate::w32::{self, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER};

/// 系统颜色下标（配色一律取系统颜色，随主题与高对比度变化）。
pub(super) type Tone = SYS_COLOR_INDEX;

// `w32` 未导出的 DrawText 标志
const DT_CENTER: u32 = 0x0001;
const DT_WORDBREAK: u32 = 0x0010;
const DT_CALCRECT: u32 = 0x0400;
const DT_NOPREFIX: u32 = 0x0800;

// 卡片用到的标志组合：单行左对齐、单行省略、居中、自动换行
pub(super) const LINE_FLAGS: u32 = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
pub(super) const VALUE_FLAGS: u32 = LINE_FLAGS | DT_END_ELLIPSIS;
pub(super) const CENTER_FLAGS: u32 = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
pub(super) const WRAP_FLAGS: u32 = DT_LEFT | DT_WORDBREAK | DT_NOPREFIX;
const CALC_FLAGS: u32 = DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX;
const CALC_ONE: u32 = DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX;

/// 由左上右下坐标构造矩形。
pub(super) fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

/// 量文本尺寸：`width` 为 0 时按单行量，否则按该宽度自动换行量多行。
pub(super) unsafe fn measure(hdc: HDC, font: HFONT, text: &str, width: i32) -> (i32, i32) {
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

/// 用指定字体与系统颜色画文本，`flags` 为 DrawText 标志。
pub(super) unsafe fn text(hdc: HDC, font: HFONT, tone: Tone, s: &str, mut rc: RECT, flags: u32) {
    let old = SelectObject(hdc, font.into());
    let _ = SetBkMode(hdc, TRANSPARENT);
    let _ = SetTextColor(hdc, COLORREF(GetSysColor(tone)));
    let mut buf: Vec<u16> = s.encode_utf16().collect();
    DrawTextW(hdc, &mut buf, &mut rc, w32::draw_text_format(flags));
    SelectObject(hdc, old);
}

/// 画圆角矩形：填充与 1px 边框都取系统颜色，`d` 为圆角椭圆直径。
pub(super) unsafe fn round_rect(hdc: HDC, rc: &RECT, d: i32, fill: Tone, edge: Tone) {
    let pen = CreatePen(PS_SOLID, 1, COLORREF(GetSysColor(edge)));
    let brush = CreateSolidBrush(COLORREF(GetSysColor(fill)));
    let old_pen = SelectObject(hdc, pen.into());
    let old_brush = SelectObject(hdc, brush.into());
    let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, d, d);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    let _ = DeleteObject(brush.into());
    let _ = DeleteObject(pen.into());
}
