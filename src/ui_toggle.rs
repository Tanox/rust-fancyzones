//! 设置面板自绘开关：`BS_OWNERDRAW` 按钮画成「标题 + 行内说明 + 右侧胶囊」。
//! 开关状态（0/1）直接存 `GWLP_USERDATA`，不分配堆内存，控件销毁无需额外释放。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::about::gdi::{measure, rect, round_rect, text, Tone, VALUE_FLAGS, WRAP_FLAGS};
use super::metrics::TOGGLE_H;
use super::widgets::{child, window_text};
use super::{
    APPEARANCE, DRAG, ID_AUTOSTART_TOGGLE, ID_TOGGLE_BASE, LABEL_TOGGLE, MISC_TOGGLES, SWITCH,
    WINDOW_BEHAVIOR, WS_TABSTOP_BIT,
};

/// 标题与说明的字体（与关于页卡片同族），字号按 DPI 现建现删。
const FACE: &str = "Microsoft YaHei UI";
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
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, isize::from(on)) };
    }
    hwnd
}

/// 当前开关状态（空句柄或未初始化都按关闭处理）。
pub(crate) fn get(hwnd: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) != 0 }
}

/// 翻转开关状态并重绘（`BN_CLICKED` 时调用）。
pub(crate) fn click(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    let next = isize::from(!get(hwnd));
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

/// 开启/关闭时的（轨道填充, 描边）系统色下标：随主题与高对比度变化。
pub(crate) fn switch_colors(on: bool) -> (Tone, Tone) {
    if on {
        (COLOR_HIGHLIGHT, COLOR_HIGHLIGHT)
    } else {
        (COLOR_WINDOW, COLOR_GRAYTEXT)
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
    unsafe { paint(draw, rc) };
}

/// 画底色、胶囊、标题与说明：行高放得下两行说明就折行，否则单行省略（完整文案见悬浮提示）。
unsafe fn paint(draw: &DRAWITEMSTRUCT, rc: RECT) {
    let hwnd = draw.hwndItem;
    let hdc = draw.hDC;
    let dpi = p::dpi_of(hwnd);
    let s = |v: i32| (v as f32 * dpi as f32 / 96.0).round() as i32;
    let bits = draw.itemState.0;
    let disabled = bits & w32::ODS_DISABLED != 0;
    // 按下时给一点底色反馈（自绘按钮没有系统按下态）
    let bg = if bits & w32::ODS_SELECTED != 0 {
        COLOR_3DLIGHT
    } else {
        COLOR_BTNFACE
    };
    FillRect(hdc, &rc, GetSysColorBrush(bg));
    let on = get(hwnd);
    let (track, knob) = switch_track(rc, on);
    let (fill, edge) = switch_colors(on);
    round_rect(hdc, &track, track.bottom - track.top, fill, edge);
    round_rect(hdc, &knob, knob.bottom - knob.top, COLOR_WINDOW, edge);
    if bits & w32::ODS_FOCUS != 0 {
        let mut ring = rc;
        let _ = InflateRect(&mut ring, -1, -1);
        FrameRect(hdc, &ring, GetSysColorBrush(COLOR_HIGHLIGHT));
    }
    let title_font = p::font(FACE, 9.0, dpi, false);
    let desc_font = p::font(FACE, 8.0, dpi, false);
    let left = rc.left + s(TEXT_PAD);
    let right = (track.left - s(TEXT_GAP)).max(left + 1);
    let title_tone = if disabled {
        COLOR_GRAYTEXT
    } else {
        COLOR_WINDOWTEXT
    };
    let title_rc = rect(left, rc.top + s(1), right, rc.top + s(19));
    text(
        hdc,
        title_font,
        title_tone,
        &window_text(hwnd),
        title_rc,
        VALUE_FLAGS,
    );
    if let Some(desc) = desc_key(GetDlgCtrlID(hwnd)).map(i18n::t) {
        let desc_rc = rect(left, rc.top + s(19), right, rc.bottom - s(2));
        let need = measure(hdc, desc_font, desc, desc_rc.right - desc_rc.left).1;
        let flags = if need <= desc_rc.bottom - desc_rc.top {
            WRAP_FLAGS
        } else {
            VALUE_FLAGS
        };
        text(hdc, desc_font, COLOR_GRAYTEXT, desc, desc_rc, flags);
    }
    let _ = DeleteObject(title_font.into());
    let _ = DeleteObject(desc_font.into());
}

/// 控件 ID → 行内说明词条键（标题取控件文字）；未登记时返回 `None`，只画标题。
fn desc_key(ctrl_id: i32) -> Option<&'static str> {
    let id = usize::try_from(ctrl_id).ok()?;
    if id == ID_AUTOSTART_TOGGLE {
        return Some("tip_autostart");
    }
    super::tooltip::tip_key(toggle_setting(id.checked_sub(ID_TOGGLE_BASE)?)?)
}

/// 第 `index` 个创建的开关对应哪个设置键（顺序必须与 `Form::build` 的创建顺序一致）。
fn toggle_setting(mut index: usize) -> Option<&'static str> {
    for group in [&DRAG[..], &WINDOW_BEHAVIOR[..], &SWITCH[..]] {
        if let Some((key, _)) = group.get(index) {
            return Some(*key);
        }
        index -= group.len();
    }
    if let Some((key, _)) = APPEARANCE.get(index) {
        return Some(*key);
    }
    index -= APPEARANCE.len();
    if index == 0 {
        return Some(LABEL_TOGGLE.0);
    }
    MISC_TOGGLES.get(index - 1).map(|(key, _)| *key)
}

#[cfg(test)]
#[path = "ui_toggle_tests.rs"]
mod tests;
