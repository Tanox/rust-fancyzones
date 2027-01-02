//! 关于页自绘卡片：窗口过程、圆角区域、双缓冲与卡片版面（图标、标题、徽标、描述、信息行）。
//! GDI 细节见 `ui_about_gdi.rs`，状态与文案见 `ui_about.rs`。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::super::metrics::{ABOUT_PAD, ROW_STEP};
use super::gdi::WRAP_FLAGS;
use super::gdi::{measure, rect, CENTER_FLAGS, LINE_FLAGS, VALUE_FLAGS};
use super::theme;
use super::{scaled, AboutState, ICON_SIZE};

use crate::draw_util::{fill_solid, round_rect_colors};

// 卡片内布局（逻辑像素 @96dpi，绘制时按 DPI 缩放）：圆角、图标与文本列间距、
// 标题与描述间距、区块间距、徽标高度/左右内边距/与标题间距、标签列与值列间距
const CARD_RADIUS: i32 = 10;
const ICON_GAP: i32 = 16;
const TITLE_GAP: i32 = 4;
const SECTION_GAP: i32 = 14;
const BADGE_H: i32 = 20;
const BADGE_PAD_X: i32 = 8;
const BADGE_GAP: i32 = 10;
const LABEL_GAP: i32 = 16;

/// # Safety
/// 由系统按窗口类注册的 `lpfnWndProc` 调用：`hwnd` 是创建它的活窗口，
/// `GWLP_USERDATA` 要么为 0、要么是 `WM_CREATE` 里 `Box::into_raw` 交接的 `AboutState`。
pub(crate) unsafe extern "system" fn about_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutState;
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SIZE => {
            set_round_region(hwnd, (*ptr).dpi);
            LRESULT(0)
        }
        WM_PAINT => {
            paint_window(hwnd, &*ptr);
            LRESULT(0)
        }
        WM_DESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// 按客户区设圆角窗口区域；区域交给系统后不能再删。
///
/// # Safety
/// `hwnd` 必须是本线程的活窗口，且只能在 `WM_SIZE` 里调（系统会立刻接管区域所有权）。
unsafe fn set_round_region(hwnd: HWND, dpi: u32) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    if rc.right > 0 && rc.bottom > 0 {
        let d = scaled(CARD_RADIUS, dpi) * 2; // 区域圆角参数是椭圆直径
        let rgn = CreateRoundRectRgn(0, 0, rc.right + 1, rc.bottom + 1, d, d);
        if !rgn.0.is_null() {
            SetWindowRgn(hwnd, Some(rgn), true);
        }
    }
}

/// 双缓冲绘制整张卡片：先画进内存位图，再一次性拷回窗口 DC。
///
/// # Safety
/// 只能在 `WM_PAINT` 里调（`BeginPaint`/`EndPaint` 必须成对且同属一个 `WM_PAINT`）；
/// `hwnd` 有效，`state` 由 `about_proc` 解引用后借出，生命周期覆盖本调用。
unsafe fn paint_window(hwnd: HWND, state: &AboutState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.right, rc.bottom);
    let mem = CreateCompatibleDC(Some(hdc));
    let bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
    let ready = w > 0 && h > 0 && !mem.0.is_null() && !bmp.0.is_null();
    if ready {
        let old = SelectObject(mem, bmp.into());
        draw_card(mem, state, w, h);
        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old);
    } else if w > 0 && h > 0 {
        draw_card(hdc, state, w, h); // 内存位图不可用时退回直接绘制
    }
    if !bmp.0.is_null() {
        let _ = DeleteObject(bmp.into());
    }
    if !mem.0.is_null() {
        let _ = DeleteDC(mem);
    }
    let _ = EndPaint(hwnd, &ps);
}

/// 卡片本体：底色与圆角描边、Hero 区、分隔线、信息行（两个按钮由原生控件自画）。
///
/// # Safety
/// `hdc` 必须是可写的有效 DC；`w`/`h` 由调用方保证为正。
unsafe fn draw_card(hdc: HDC, state: &AboutState, w: i32, h: i32) {
    let s = |v: i32| scaled(v, state.dpi);
    let pad = s(ABOUT_PAD);
    let right = w - pad;
    let full = rect(0, 0, w, h);
    let th = theme::palette();
    fill_solid(hdc, &full, COLORREF(th.sheet));
    round_rect_colors(hdc, &full, s(CARD_RADIUS) * 2, th.sheet, th.edge);
    let divider = draw_hero(hdc, state, pad, right) + s(SECTION_GAP);
    let line = rect(pad, divider, right, divider + 1);
    fill_solid(hdc, &line, COLORREF(th.divider));
    draw_rows(hdc, state, pad, right, divider + s(SECTION_GAP) + 1);
}

/// Hero 区：应用图标 + 标题 + 版本徽标 + 描述，返回 Hero 区底部 y。
///
/// # Safety
/// 同 `draw_card`：`hdc` 有效；`state.icon`/字体句柄由 `AboutState` 持有，本函数只借用。
unsafe fn draw_hero(hdc: HDC, state: &AboutState, pad: i32, right: i32) -> i32 {
    let s = |v: i32| scaled(v, state.dpi);
    let th = theme::palette();
    let icon = s(ICON_SIZE);
    let text_x = pad + icon + s(ICON_GAP);
    let text_right = right.max(text_x + 1);
    let tf = state.title_font;
    let bf = state.badge_font;
    let body = state.body_font;
    let ver = &state.version;
    if !state.icon.0.is_null() {
        let _ = DrawIconEx(hdc, pad, pad, state.icon, icon, icon, 0, None, DI_NORMAL);
    }
    // 标题：粗体应用名，与版本徽标共用一行
    let (title_w, title_h) = measure(hdc, tf, &state.title, 0);
    let title_h = title_h.max(s(BADGE_H));
    let cell = rect(text_x, pad, text_right, pad + title_h);
    theme::text(hdc, tf, th.text, &state.title, cell, LINE_FLAGS);
    // 版本徽标：胶囊底色 + 反色文字，与标题行垂直居中
    let (badge_w, badge_h) = measure(hdc, bf, ver, 0);
    let wide = badge_w + 2 * s(BADGE_PAD_X);
    let tall = s(BADGE_H).max(badge_h + s(4));
    let left = (text_x + title_w + s(BADGE_GAP)).min((text_right - wide).max(text_x));
    let top = pad + ((title_h - tall) / 2).max(0);
    let pill = rect(left, top, left + wide, top + tall);
    round_rect_colors(hdc, &pill, tall, th.accent, th.accent);
    theme::text(hdc, bf, th.on_accent, ver, pill, CENTER_FLAGS);
    // 描述：宽度固定，行数随语言自然换行
    let desc_top = pad + title_h + s(TITLE_GAP);
    let desc_w = (text_right - text_x).max(1);
    let (_, desc_h) = measure(hdc, body, &state.desc, desc_w);
    let desc = rect(text_x, desc_top, text_right, desc_top + desc_h);
    theme::text(hdc, body, th.muted, &state.desc, desc, WRAP_FLAGS);
    (pad + icon).max(desc_top + desc_h)
}

/// 信息区：左列标签（灰）右列值（正文色），值列单行省略。
///
/// # Safety
/// 同 `draw_card`：`hdc` 有效；`state.rows` 只读遍历，字体句柄只借用不释放。
unsafe fn draw_rows(hdc: HDC, state: &AboutState, pad: i32, right: i32, top: i32) {
    let body = state.body_font;
    let th = theme::palette();
    let row_h = scaled(ROW_STEP, state.dpi);
    let label_w = state
        .rows
        .iter()
        .filter_map(|(label, _)| label.as_deref())
        .map(|label| measure(hdc, body, label, 0).0)
        .max()
        .unwrap_or(0);
    let mut column = 0;
    if label_w > 0 {
        column = label_w + scaled(LABEL_GAP, state.dpi);
    }
    for (index, (label, value)) in state.rows.iter().enumerate() {
        let y = top + index as i32 * row_h;
        let mut left = pad;
        if let Some(label) = label {
            let cell = rect(pad, y, pad + column, y + row_h);
            theme::text(hdc, body, th.muted, label, cell, LINE_FLAGS);
            left = pad + column;
        }
        let cell = rect(left, y, right.max(left + 1), y + row_h);
        theme::text(hdc, body, th.text, value, cell, VALUE_FLAGS);
    }
}
