//! 卡片控件内核：状态、段数换算、滚动条同步、窗口类注册与状态取用。对外 API 见 `editor_cards_api.rs`，
//! 窗口过程与创建见 `editor_cards_window.rs`，绘制见 `editor_cards_paint.rs`，几何见 `editor_cards_geom.rs`。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{COLOR_BTNFACE, HBRUSH, HFONT};
use windows::Win32::UI::Controls::SetScrollInfo;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::backend::ZoneRect;
use crate::fzcore::overlay_render::ZoneStyle;
use crate::platform as p;
use crate::w32::{self, ScrollInfo};

use super::backbuffer::BackBuffer;
use super::cards_geom as geom;

/// 卡片控件 id（父窗口 `WM_COMMAND` 的 `LOWORD`）。
pub(crate) const ID_CARDS: usize = 1010;
/// 控件 → 父窗口的通知码（`WM_COMMAND` 的 `HIWORD`）。
pub(crate) const NOTIFY_SELECT: u32 = 1;
pub(crate) const NOTIFY_ACTIVATE: u32 = 2;
pub(crate) const NOTIFY_DELETE: u32 = 3;

pub(super) const CLASS_NAME: &str = "rust-fancyzones-cardgrid";

/// 一张卡片的内容（模板卡与自定义卡同构）。
pub(crate) struct CardItem {
    /// 已本地化的名称（模板取词条、布局取 `layout.name`）。
    pub(crate) title: String,
    /// 徽标词条键（默认 H/V），`None` 不画。
    pub(crate) badge: Option<&'static str>,
    /// 归一化分区（0..1，缩略图几何，重建时算好）。
    pub(crate) zones: Vec<ZoneRect>,
}

/// 卡片控件状态（由 `GWLP_USERDATA` 持有，`WM_DESTROY` 时取回并 drop）。
pub(crate) struct CardGridState {
    pub(super) items: Vec<CardItem>,
    pub(super) template_count: usize,
    pub(super) cursor: Option<usize>,
    pub(super) selected: Option<usize>,
    pub(super) hover: Option<usize>,
    pub(super) scroll: i32,
    pub(super) cols: usize,
    pub(super) view: RECT,
    pub(super) scale: f32,
    pub(super) font: HFONT,
    pub(super) font_bold: HFONT,
    pub(super) style: ZoneStyle,
    pub(super) focused: bool,
    pub(super) buffer: BackBuffer,
}

impl CardGridState {
    /// 自定义卡数量（内容只有「模板」「自定义」两段）。
    pub(super) fn custom_count(&self) -> usize {
        self.items.len().saturating_sub(self.template_count)
    }

    /// 内容总高（每次现算，避免重建后状态不同步）。
    pub(super) fn content_h(&self) -> i32 {
        geom::content_height(
            self.template_count,
            self.custom_count(),
            self.cols.max(1),
            self.scale,
        )
    }

    pub(super) fn view_h(&self) -> i32 {
        (self.view.bottom - self.view.top).max(0)
    }

    pub(super) fn max_scroll(&self) -> i32 {
        (self.content_h() - self.view_h()).max(0)
    }

    /// 全部卡片矩形（内容坐标，未减滚动偏移）。
    pub(super) fn rects(&self) -> Vec<RECT> {
        geom::card_rects(
            self.template_count,
            self.custom_count(),
            self.cols.max(1),
            self.scale,
        )
    }

    /// 把滚动偏移钳回合法范围并同步滚动条。
    pub(super) fn sync_scroll(&mut self, hwnd: HWND) {
        self.scroll = geom::clamp_scroll(self.scroll, self.content_h(), self.view_h());
        let info = ScrollInfo {
            cb_size: std::mem::size_of::<ScrollInfo>() as u32,
            f_mask: w32::SIF_RANGE | w32::SIF_PAGE | w32::SIF_POS,
            n_min: 0,
            n_max: self.content_h(),
            n_page: self.view_h() as u32,
            n_pos: self.scroll,
            n_track_pos: 0,
        };
        // SAFETY: `info` 只读借用，`cb_size` 已按结构体大小填好；`hwnd` 为当前
        // 控件的窗口句柄，消息处理期间必然有效。
        unsafe {
            SetScrollInfo(
                hwnd,
                SB_VERT,
                &info as *const ScrollInfo as *const SCROLLINFO,
                true,
            );
        }
    }
}

/// 取窗口状态；`GWLP_USERDATA` 未设置（创建早期 / 已销毁）时返回 `None`。
pub(crate) fn state_of(hwnd: HWND) -> Option<&'static mut CardGridState> {
    if hwnd.0.is_null() {
        return None;
    }
    // SAFETY: 无指针入参，只读窗口的 GWLP_USERDATA 槽位；`hwnd` 由调用方保证有效。
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut CardGridState;
    // SAFETY: 该槽位只由卡片控件在 WM_CREATE 里 `Box::into_raw` 写入、WM_DESTROY
    // 里回收一次，句柄存活期间指向有效 `CardGridState`；上面已判空。
    (!ptr.is_null()).then(|| unsafe { &mut *ptr })
}

/// 注册卡片控件窗口类（窗口过程在 `editor_cards_window.rs`）。
pub(crate) fn register(inst: HINSTANCE) -> bool {
    let class = p::wide(CLASS_NAME);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_DBLCLKS,
        lpfnWndProc: Some(super::cards_window::cards_proc),
        hInstance: inst,
        hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
        lpszClassName: PCWSTR(class.as_ptr()),
        ..Default::default()
    };
    // SAFETY: `wc` 里唯一的指针指向本函数栈上的宽串 `class`，调用返回前一直有效；
    // 窗口过程 `cards_proc` 为 `extern "system"`，签名与 WNDCLASSEXW 要求一致。
    unsafe { RegisterClassExW(&wc) != 0 }
}
