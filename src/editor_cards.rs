//! 编辑器布局卡片网格控件（自绘窗口类 `FZCardGrid`）：状态、窗口过程与对外 API。
//! 卡片绘制见 `editor_cards_paint.rs`，输入与滚动见 `editor_cards_input.rs`，
//! 排布与命中几何见 `editor_cards_geom.rs`，主窗口侧同步见 `editor_cards_sync.rs`。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, EndPaint, COLOR_BTNFACE, HBRUSH, HFONT, PAINTSTRUCT, SRCCOPY,
};
use windows::Win32::UI::Controls::SetScrollInfo;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::backend::ZoneRect;
use crate::fzcore::overlay_render::ZoneStyle;
use crate::platform as p;
use crate::w32::{self, ScrollInfo};

use super::backbuffer::BackBuffer;
use super::cards_geom as geom;
use super::cards_paint;

/// 卡片控件 id（父窗口 `WM_COMMAND` 的 `LOWORD`）。
pub(crate) const ID_CARDS: usize = 1010;
/// 控件 → 父窗口的通知码（`WM_COMMAND` 的 `HIWORD`）。
pub(crate) const NOTIFY_SELECT: u32 = 1;
pub(crate) const NOTIFY_ACTIVATE: u32 = 2;
pub(crate) const NOTIFY_DELETE: u32 = 3;

const CLASS_NAME: &str = "rust-fancyzones-cardgrid";
const WS_TABSTOP: u32 = 0x0001_0000;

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

unsafe extern "system" fn cards_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut CardGridState;
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;
    match msg {
        WM_SIZE => {
            state.on_resize(hwnd);
            LRESULT(0)
        }
        WM_PAINT => {
            paint(hwnd, state);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_LBUTTONDOWN => {
            state.on_down(hwnd, lparam);
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            state.on_double_click(hwnd, lparam);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            state.on_move(hwnd, lparam);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            state.on_wheel(hwnd, wparam);
            LRESULT(0)
        }
        WM_VSCROLL => {
            state.on_vscroll(hwnd, wparam, lparam);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            state.on_key(hwnd, wparam.0 as u16);
            LRESULT(0)
        }
        WM_SETFOCUS => {
            state.focused = true;
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            state.focused = false;
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_GETDLGCODE => LRESULT(4), // DLGC_WANTALLKEYS：方向键与 Enter 不被对话框导航吞掉
        WM_DESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            // 字体句柄归主窗口所有，这里只释放离屏位图与内存 DC
            drop(Box::from_raw(ptr));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn paint(hwnd: HWND, state: &mut CardGridState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let w = state.view.right - state.view.left;
    let h = state.view.bottom - state.view.top;
    let buffered = match state.buffer.acquire(hdc, w, h) {
        Some(mem) => {
            cards_paint::draw_frame(state, mem);
            unsafe {
                let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
            }
            true
        }
        None => false,
    };
    if !buffered {
        cards_paint::draw_frame(state, hdc);
    }
    unsafe {
        let _ = EndPaint(hwnd, &ps);
    }
}

fn state_of(hwnd: HWND) -> Option<&'static mut CardGridState> {
    if hwnd.0.is_null() {
        return None;
    }
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut CardGridState;
    (!ptr.is_null()).then(|| unsafe { &mut *ptr })
}

/// 注册卡片控件窗口类。
pub(crate) fn register(inst: HINSTANCE) -> bool {
    let class = p::wide(CLASS_NAME);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_DBLCLKS,
        lpfnWndProc: Some(cards_proc),
        hInstance: inst,
        hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
        lpszClassName: PCWSTR(class.as_ptr()),
        ..Default::default()
    };
    unsafe { RegisterClassExW(&wc) != 0 }
}

/// 创建卡片控件（尺寸由主窗口 `layout()` 落位；字体由 `set_font` 下发）。
pub(crate) fn create(parent: HWND, id: usize, inst: HINSTANCE) -> HWND {
    let class = p::wide(CLASS_NAME);
    let text = p::wide("");
    let state = Box::new(CardGridState {
        items: Vec::new(),
        template_count: 0,
        cursor: None,
        selected: None,
        hover: None,
        scroll: 0,
        cols: 1,
        view: RECT::default(),
        scale: crate::draw_util::dpi_scale(p::dpi_of(parent)),
        font: HFONT::default(),
        font_bold: HFONT::default(),
        style: preview_style(),
        focused: false,
        buffer: BackBuffer::new(),
    });
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class.as_ptr()),
            PCWSTR(text.as_ptr()),
            w32::style(
                w32::WS_CHILD
                    | w32::WS_VISIBLE
                    | w32::WS_VSCROLL
                    | WS_TABSTOP
                    | w32::WS_CLIPSIBLINGS,
            ),
            0,
            0,
            10,
            10,
            Some(parent),
            Some(HMENU(id as *mut c_void)),
            Some(inst),
            None,
        )
    }
    .unwrap_or_default();
    if !hwnd.0.is_null() {
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        }
    }
    hwnd
}

/// 无设置来源时的中性缩略图配色（主窗口随后用 `set_style` 覆盖为设置里的配色）。
fn preview_style() -> ZoneStyle {
    let rgb = crate::fzcore::overlay_render::rgb;
    ZoneStyle {
        zone_color: rgb((0, 140, 255)),
        border_color: rgb((255, 255, 255)),
        highlight_color: rgb((255, 200, 0)),
        number_color: rgb((0, 0, 0)),
        show_number: false,
        dpi: 96,
    }
}

/// 换内容：重算列数与滚动范围并重绘（只保留仍合法的选中/光标）。
pub(crate) fn set_items(hwnd: HWND, items: Vec<CardItem>, template_count: usize) {
    let Some(state) = state_of(hwnd) else { return };
    state.items = items;
    state.template_count = template_count.min(state.items.len());
    let len = state.items.len();
    state.cursor = state.cursor.filter(|i| *i < len);
    state.selected = state
        .selected
        .filter(|i| *i >= state.template_count && *i < len);
    state.hover = None;
    state.cols = geom::cols_for((state.view.right - state.view.left).max(1), state.scale);
    state.sync_scroll(hwnd);
    w32::invalidate(hwnd);
}

pub(crate) fn set_selected(hwnd: HWND, index: Option<usize>) {
    let Some(state) = state_of(hwnd) else { return };
    let next = index.filter(|i| state.items.get(*i).is_some());
    if state.selected == next {
        return;
    }
    state.selected = next;
    if let Some(index) = next {
        state.reveal(hwnd, index);
    }
    w32::invalidate(hwnd);
}

pub(crate) fn set_cursor(hwnd: HWND, index: Option<usize>) {
    let Some(state) = state_of(hwnd) else { return };
    state.cursor = index.filter(|i| state.items.get(*i).is_some());
    w32::invalidate(hwnd);
}

pub(crate) fn selected(hwnd: HWND) -> Option<usize> {
    state_of(hwnd).and_then(|state| state.selected)
}

pub(crate) fn cursor(hwnd: HWND) -> Option<usize> {
    state_of(hwnd).and_then(|state| state.cursor)
}

/// 内容回到顶部：打开编辑器时先展示模板段与两个段头，而不是跳到已选中的自定义卡。
pub(crate) fn scroll_to_top(hwnd: HWND) {
    let Some(state) = state_of(hwnd) else { return };
    if state.scroll == 0 {
        return;
    }
    state.scroll = 0;
    state.sync_scroll(hwnd);
    w32::invalidate(hwnd);
}

pub(crate) fn set_scale(hwnd: HWND, scale: f32) {
    let Some(state) = state_of(hwnd) else { return };
    state.scale = scale.max(0.5);
    state.cols = geom::cols_for((state.view.right - state.view.left).max(1), state.scale);
    state.sync_scroll(hwnd);
    w32::invalidate(hwnd);
}

pub(crate) fn set_font(hwnd: HWND, font: HFONT, font_bold: HFONT) {
    let Some(state) = state_of(hwnd) else { return };
    state.font = font;
    state.font_bold = font_bold;
    w32::invalidate(hwnd);
}

pub(crate) fn set_style(hwnd: HWND, style: ZoneStyle) {
    let Some(state) = state_of(hwnd) else { return };
    state.style = style;
    w32::invalidate(hwnd);
}

pub(crate) fn focus(hwnd: HWND) {
    if !hwnd.0.is_null() {
        unsafe {
            let _ = SetFocus(Some(hwnd));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_codes_and_id_do_not_collide_with_existing_controls() {
        // 既有控件 id 1001–1009：卡片控件 id 与三个通知码必须自洽且不进该区间
        assert_eq!(
            (ID_CARDS, NOTIFY_SELECT, NOTIFY_ACTIVATE, NOTIFY_DELETE),
            (1010, 1, 2, 3)
        );
        const { assert!(ID_CARDS > 1009) };
        // 通知码只占 `HIWORD`，与 id 拼在同一个 `wparam` 里
        const { assert!(NOTIFY_DELETE < 0x10000) };
    }
}
