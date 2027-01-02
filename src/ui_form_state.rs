//! 设置面板窗体的字段分组：把「滚动容器 + 页签」这一组彼此强相关的状态从 `Form`
//! 的平坦字段表里拆出来。方法仍各自 `impl Form`，只是取值路径变成 `self.pane.*`。

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HFONT;

use crate::draw_util::{dpi_scale, FONT_FACE, MONO_FONT_FACE};
use crate::platform::font;

/// 滚动容器与页签状态：内容高度、可视高度、当前页号与每页的滚动位置。
pub(super) struct Pane {
    pub(super) scroll: HWND,
    pub(super) tab: HWND,
    pub(super) tab_index: usize,
    pub(super) tab_scroll: Vec<i32>,
    pub(super) scroll_y: i32,
    pub(super) content_h: i32,
    pub(super) view_h: i32,
}

impl Pane {
    /// `pages` 是页签数量，用来给每页滚动位置开槽；页号与滚动位置都由调用方随后设置。
    pub(super) fn new(scroll: HWND, pages: usize) -> Self {
        Self {
            scroll,
            tab: HWND::default(),
            tab_index: 0,
            tab_scroll: vec![0; pages],
            scroll_y: 0,
            content_h: 0,
            view_h: 0,
        }
    }
}

/// 字体与度量：DPI、按 96 基准算出的缩放系数，以及两条控件字体（正文/等宽）。
/// 三者在建控件、排版、自绘里总是一起用，单独散放容易被漏同步（改 DPI 却漏换字体）。
pub(super) struct Metrics {
    pub(super) dpi: u32,
    pub(super) scale: f32,
    pub(super) font: HFONT,
    pub(super) mono: HFONT,
}

impl Metrics {
    /// 字体按面板固定字号 9pt 建，随 `dpi` 缩放；句柄由窗体在销毁时统一释放。
    pub(super) fn new(dpi: u32) -> Self {
        Self {
            dpi,
            scale: dpi_scale(dpi),
            font: font(FONT_FACE, 9.0, dpi, false),
            mono: font(MONO_FONT_FACE, 9.0, dpi, false),
        }
    }
}
