//! 卡片控件的窗口过程、整帧绘制与创建（`editor_cards.rs` 的兄弟模块）。
//! 状态与度量见 `editor_cards.rs`，绘制细节见 `editor_cards_paint.rs`。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{BeginPaint, BitBlt, EndPaint, HFONT, PAINTSTRUCT, SRCCOPY};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::overlay_render::ZoneStyle;
use crate::platform as p;
use crate::w32;

use super::backbuffer::BackBuffer;
use super::cards::{CardGridState, CLASS_NAME};
use super::cards_paint;

/// # Safety
/// 由系统按卡片控件窗口类注册的 `lpfnWndProc` 调用：`hwnd` 是活控件窗口，
/// `GWLP_USERDATA` 要么为 0、要么是 `WM_CREATE` 里用 `Box::into_raw` 交接的 `CardGridState`。
pub(super) unsafe extern "system" fn cards_proc(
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
    // SAFETY: 只在 `WM_PAINT` 分支调用；`ps` 是本帧栈变量出参，`hdc` 与下面的 `EndPaint` 配对。
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let w = state.view.right - state.view.left;
    let h = state.view.bottom - state.view.top;
    let buffered = match state.buffer.acquire(hdc, w, h) {
        Some(mem) => {
            cards_paint::draw_frame(state, mem);
            // SAFETY: `mem` 是本帧 `acquire` 得到的离屏 DC，`hdc` 来自配对的 `BeginPaint`；
            // 尺寸取自 `state.view`，`BitBlt` 只在本调用内读取。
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
    // SAFETY: 与上面的 `BeginPaint` 同属一次 `WM_PAINT`，`ps` 期间未被移走。
    unsafe {
        let _ = EndPaint(hwnd, &ps);
    }
}

/// 创建卡片控件（尺寸由主窗口 `layout()` 落位；字体由 `cards_api::set_font` 下发）。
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
        style: neutral_style(),
        focused: false,
        buffer: BackBuffer::new(),
    });
    // SAFETY: `class`/`text` 是活到本调用返回的宽串；`state` 此时仍是普通值，
    // 真正的所有权交接发生在下面 `SetWindowLongPtrW`，本调用不接管任何指针。
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class.as_ptr()),
            PCWSTR(text.as_ptr()),
            w32::style(
                w32::WS_CHILD
                    | w32::WS_VISIBLE
                    | w32::WS_VSCROLL
                    | w32::WS_TABSTOP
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
        // SAFETY: `Box::into_raw` 把所有权交出、不再由本函数释放；该裸指针此后只被
        // `cards::state_of` 借用，并由 `WM_DESTROY` 里 `Box::from_raw` 回收一次。
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        }
    }
    hwnd
}

/// 无设置来源时的中性缩略图配色（主窗口随后用 `cards_api::set_style` 覆盖为设置里的配色）。
fn neutral_style() -> ZoneStyle {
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
