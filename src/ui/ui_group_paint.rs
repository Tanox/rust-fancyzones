//! 自绘分组框的绘制：底色 + 圆角边框 + 折叠箭头 + 粗体标题（`ui_group` 的绘制出口）。
//!
//! 单独成文件是为了让 `ui_group`（窗口过程与折叠状态）保持在单文件行数上限内；
//! 配色统一走 `ui_theme` 调色板，浅色主题下取系统颜色、暗色主题下取自绘常量。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::draw_util::{cached_font, round_rect_colors, scaled};
use crate::platform as p;

use super::about::gdi::{rect, CENTER_FLAGS, LINE_FLAGS};
use super::group::{is_collapsed, ARROW_W, PAD_LEFT, PAD_RIGHT, TITLE_H, TITLE_TOP};
use super::theme;
use super::widgets::window_text;

/// 画一个分组框：底色 + 圆角边框 + 箭头 + 粗体标题。
///
/// # Safety
/// 只由 `group_proc` 的 `WM_PAINT` 调用；`hwnd` 必须是有效的本进程窗口。
pub(super) unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let dpi = p::dpi_of(hwnd);
    let th = theme::palette();
    let _ = FillRect(hdc, &rc, theme::background_brush());
    if rc.right - rc.left > 4 && rc.bottom - rc.top > 4 {
        round_rect_colors(hdc, &rc, scaled(dpi, 10), th.group, th.edge);
    }
    let band = scaled(dpi, TITLE_H);
    let arrow = if is_collapsed(hwnd) {
        "\u{25B8}"
    } else {
        "\u{25BE}"
    };
    let left = rc.left + scaled(dpi, PAD_LEFT);
    let top = rc.top + scaled(dpi, TITLE_TOP);
    let font = cached_font(9.0, true, dpi);
    let arrow_w = scaled(dpi, ARROW_W);
    let arrow_rc = rect(left, top, left + arrow_w, top + band);
    theme::text(hdc, font, th.text, arrow, arrow_rc, CENTER_FLAGS);
    let right = (rc.right - scaled(dpi, PAD_RIGHT)).max(left + arrow_w + 1);
    let title_rc = rect(left + arrow_w, top, right, top + band);
    let title = window_text(hwnd);
    theme::text(hdc, font, th.text, &title, title_rc, LINE_FLAGS);
    let _ = EndPaint(hwnd, &ps);
}
