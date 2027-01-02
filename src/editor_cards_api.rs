//! 卡片控件对外 API：换内容、选中/光标、DPI 与字体、配色、滚动复位与焦点。
//! 状态与窗口过程在 `editor_cards.rs`，这里只做「取状态 → 改字段 → 失效重绘」。

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HFONT;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;

use crate::fzcore::overlay_render::ZoneStyle;
use crate::w32;

use super::cards::{state_of, CardItem};
use super::cards_geom as geom;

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

pub(crate) fn focus(hwnd: HWND) {
    if !hwnd.0.is_null() {
        // SAFETY: 句柄已判非空；`SetFocus` 只改焦点，窗口失效时失败被忽略。
        unsafe {
            let _ = SetFocus(Some(hwnd));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::cards::{ID_CARDS, NOTIFY_ACTIVATE, NOTIFY_DELETE, NOTIFY_SELECT};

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
