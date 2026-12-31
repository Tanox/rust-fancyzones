//! 布局名标签的绘制：文字测量与背景/文字绘制。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::platform;

use super::{label_cell, Label};

/// 量出文字尺寸（像素）。
pub(super) unsafe fn measure(hwnd: HWND, font: HFONT, text: &str) -> (i32, i32) {
    let hdc = GetDC(Some(hwnd));
    let old = SelectObject(hdc, font.into());
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    let mut area = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    DrawTextW(
        hdc,
        &mut buf,
        &mut area,
        DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
    );
    SelectObject(hdc, old);
    let _ = ReleaseDC(Some(hwnd), hdc);
    (area.right - area.left, area.bottom - area.top)
}

/// 绘制标签背景与文字。
pub(super) unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let label = label_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let mut area = RECT::default();
    let _ = GetClientRect(hwnd, &mut area);
    let brush = CreateSolidBrush(label.background_color);
    FillRect(hdc, &area, brush);
    let _ = DeleteObject(brush.into());
    if !label.text.is_empty() {
        let font = make_font(&label);
        let old = SelectObject(hdc, font.into());
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, label.text_color);
        let mut buf: Vec<u16> = label.text.encode_utf16().collect();
        DrawTextW(
            hdc,
            &mut buf,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }
    let _ = EndPaint(hwnd, &ps);
}

/// 标签字号按像素给出，换算成点值交给 GDI 字体创建。
pub(super) fn point_size(font_size: i32, dpi: u32) -> f32 {
    font_size as f32 * 72.0 / dpi.max(96) as f32
}

/// 供绘制模块复用的字体创建。
pub(super) fn make_font(label: &Label) -> HFONT {
    let dpi = label.dpi.max(96);
    platform::font(
        crate::draw_util::ZONE_FONT_FACE,
        point_size(label.font_size, dpi),
        dpi,
        true,
    )
}
