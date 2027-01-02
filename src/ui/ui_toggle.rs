//! 设置面板自绘开关：`BS_OWNERDRAW` 按钮画成「标题 + 行内说明 + 右侧胶囊」。
//! 开关状态（0/1）直接存 `GWLP_USERDATA`，不分配堆内存，控件销毁无需额外释放。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::draw_util::{cached_font, fill_solid, frame_solid, round_rect_colors, scaled};
use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::about::gdi::{measure, rect, VALUE_FLAGS, WRAP_FLAGS};
use super::metrics::TOGGLE_H;
use super::theme;
use super::widgets::{child, window_text};
use super::WS_TABSTOP_BIT;

#[path = "ui_toggle_keys.rs"]
pub(super) mod keys;
/// 轨道高度、右边距与滑块内嵌（逻辑像素）：胶囊宽高比 2:1。
const TRACK_H: i32 = 20;
const TRACK_GAP: i32 = 12;
const KNOB_INSET: i32 = 2;
/// 文本左侧内缩与与开关之间的留白（逻辑像素）。
const TEXT_PAD: i32 = 4;
const TEXT_GAP: i32 = 8;

/// 创建自绘开关：`BS_OWNERDRAW` 按钮（保留 Tab / 空格 / `BN_CLICKED`），文字即无障碍名称。
pub(crate) fn create(parent: HWND, id: usize, title: &str, on: bool, inst: HINSTANCE) -> HWND {
    let hwnd = child(
        parent,
        w!("BUTTON"),
        title,
        w32::BS_OWNERDRAW | WS_TABSTOP_BIT,
        0,
        id,
        inst,
    );
    if !hwnd.0.is_null() {
        // SAFETY: 布尔当整数写 `GWLP_USERDATA`，不存指针；`get`/`click` 只按整数读。
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, isize::from(on)) };
    }
    hwnd
}

/// 当前开关状态（空句柄或未初始化都按关闭处理）。
pub(crate) fn get(hwnd: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    // SAFETY: 读自己写进去的整数状态位（0/1），不解引用任何指针。
    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) != 0 }
}

/// 翻转开关状态并重绘（`BN_CLICKED` 时调用）。
pub(crate) fn click(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    let next = isize::from(!get(hwnd));
    // SAFETY: 同 `create`——整数状态位覆盖写，无指针语义。
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, next) };
    w32::invalidate(hwnd);
}

/// 给定整行矩形，算出开关轨道与滑块：轨道贴右竖直居中，滑块内嵌在轨道内不越界。
pub(crate) fn switch_track(rc: RECT, on: bool) -> (RECT, RECT) {
    let row_h = (rc.bottom - rc.top).max(1);
    let scale = |v: i32| (v as f32 * row_h as f32 / TOGGLE_H as f32).round() as i32;
    let track_h = scale(TRACK_H).max(8);
    let track_w = track_h * 2;
    let right = (rc.right - scale(TRACK_GAP)).max(rc.left);
    let left = (right - track_w).max(rc.left);
    let top = rc.top + ((row_h - track_h) / 2).max(0);
    let track = rect(left, top, (left + track_w).min(rc.right), top + track_h);
    let inset = scale(KNOB_INSET);
    let side = (track_h - inset * 2).max(2);
    let knob_left = if on {
        track.right - inset - side
    } else {
        track.left + inset
    };
    let knob = rect(
        knob_left,
        track.top + inset,
        knob_left + side,
        track.top + inset + side,
    );
    (track, knob)
}

/// 开启/关闭时的（轨道填充, 描边）配色：取自当前主题调色板。
pub(crate) fn switch_colors(on: bool) -> (u32, u32) {
    let th = theme::palette();
    if on {
        (th.accent, th.accent)
    } else {
        (th.field, th.muted)
    }
}

/// 按 `DRAWITEMSTRUCT` 画一行开关；非按钮或不带 DC 时安全返回。
pub(crate) fn draw(draw: &DRAWITEMSTRUCT) {
    if draw.CtlType.0 != w32::ODT_BUTTON || draw.hDC.0.is_null() {
        return;
    }
    let rc = draw.rcItem;
    if rc.right <= rc.left || rc.bottom <= rc.top {
        return;
    }
    // SAFETY: `draw` 由系统在 `WM_DRAWITEM` 里给出（含有效 HDC 与控件句柄），
    // `rc` 已判非退化；`paint` 只往里画、不释放 DC。
    unsafe { paint(draw, rc) };
}

/// 画底色、胶囊、标题与说明：标题与说明作为一个整体在行内垂直居中，
/// 说明按可用宽度折行（单列排版下行宽足够放两行，v2.0.128 起不再出现省略号）。
/// # Safety
///
/// `draw` 必须是系统在 `WM_DRAWITEM` 里给出的 `DRAWITEMSTRUCT`（`hDC` 与 `hwndItem`
/// 有效），`rc` 是其 `rcItem` 或已判非退化的子矩形。
unsafe fn paint(draw: &DRAWITEMSTRUCT, rc: RECT) {
    let hwnd = draw.hwndItem;
    let hdc = draw.hDC;
    let dpi = p::dpi_of(hwnd);
    let s = |v: i32| scaled(dpi, v);
    let th = theme::palette();
    let bits = draw.itemState.0;
    let disabled = bits & w32::ODS_DISABLED != 0;
    // 按下时给一点底色反馈（自绘按钮没有系统按下态）；底色跟随分组框，暗色下才不露底
    let bg = if bits & w32::ODS_SELECTED != 0 {
        th.divider
    } else {
        th.group
    };
    fill_solid(hdc, &rc, COLORREF(bg));
    let on = get(hwnd);
    let (track, knob) = switch_track(rc, on);
    let (fill, edge) = switch_colors(on);
    round_rect_colors(hdc, &track, track.bottom - track.top, fill, edge);
    let knob_fill = if on { th.on_accent } else { th.handle };
    round_rect_colors(hdc, &knob, knob.bottom - knob.top, knob_fill, edge);
    if bits & w32::ODS_FOCUS != 0 {
        let mut ring = rc;
        let _ = InflateRect(&mut ring, -1, -1);
        frame_solid(hdc, &ring, COLORREF(th.accent));
    }
    let title_font = cached_font(9.0, false, dpi);
    let desc_font = cached_font(8.0, false, dpi);
    let left = rc.left + s(TEXT_PAD);
    let right = (track.left - s(TEXT_GAP)).max(left + 1);
    let title_color = if disabled { th.muted } else { th.text };
    let desc = keys::desc_key(GetDlgCtrlID(hwnd)).map(i18n::t);
    // 说明的画布高度：整行减去标题行，再按实际需要收窄，便于整体垂直居中
    let title_h = s(17);
    let desc_top_max = rc.bottom - s(2);
    let desc_space = (desc_top_max - (rc.top + title_h)).max(0);
    let desc_h = match desc {
        Some(text) => {
            let need = measure(hdc, desc_font, text, right - left).1;
            need.min(desc_space).max(0)
        }
        None => 0,
    };
    let block = title_h + desc_h;
    let top = rc.top + ((rc.bottom - rc.top - block) / 2).max(s(1));
    let title_rc = rect(left, top, right, top + title_h);
    theme::text(
        hdc,
        title_font,
        title_color,
        &window_text(hwnd),
        title_rc,
        VALUE_FLAGS,
    );
    if let Some(desc) = desc {
        let desc_rc = rect(left, top + title_h, right, top + title_h + desc_h);
        theme::text(hdc, desc_font, th.muted, desc, desc_rc, WRAP_FLAGS);
    }
}

#[cfg(test)]
#[path = "ui_toggle_tests.rs"]
mod tests;
