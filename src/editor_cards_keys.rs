//! 卡片控件键盘输入：方向键/Home/End 跨两段移动光标、Enter/Space 激活、Delete 删除、PageUp/PageDown 翻页、Tab 跳焦点。
//! 鼠标与滚轮见 `editor_cards_input.rs`；由 `editor_cards.rs` 的窗口过程调用。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32;

use super::cards::CardGridState;
use super::cards_geom::{self as geom, Nav};
use super::cards_input::notify;

impl CardGridState {
    pub(super) fn on_key(&mut self, hwnd: HWND, vk: u16) {
        let len = self.items.len();
        let cols = self.cols.max(1);
        let nav = match vk {
            0x25 => Some(Nav::Left),
            0x27 => Some(Nav::Right),
            0x26 => Some(Nav::Up),
            0x28 => Some(Nav::Down),
            0x24 => Some(Nav::Home),
            0x23 => Some(Nav::End),
            _ => None,
        };
        if let Some(nav) = nav {
            let Some(next) = geom::next_index(self.cursor, len, nav, cols) else {
                return;
            };
            let had = self.selected;
            self.cursor = Some(next);
            if next >= self.template_count {
                self.selected = Some(next);
            }
            self.reveal(hwnd, next);
            w32::invalidate(hwnd);
            if next >= self.template_count && had != Some(next) {
                notify(hwnd, super::cards::NOTIFY_SELECT);
            }
            return;
        }
        match vk {
            0x0D | 0x20 => notify(hwnd, super::cards::NOTIFY_ACTIVATE), // Enter / Space
            0x2E => notify(hwnd, super::cards::NOTIFY_DELETE),          // Delete：父窗口二次确认
            0x21 => self.scroll_by(hwnd, -self.view_h()),               // PageUp
            0x22 => self.scroll_by(hwnd, self.view_h()),                // PageDown
            0x09 => focus_next(hwnd), // Tab：控件吞了键，显式跳焦点
            _ => {}
        }
    }
}

fn focus_next(hwnd: HWND) {
    // SAFETY: `hwnd` 是本类窗口句柄，两个查询都不接管所有权；取不到父窗口/下一个 Tab 项时
    // 返回空句柄，下面按「不移动焦点」处理。
    let parent = unsafe { GetParent(hwnd) }.unwrap_or_default();
    // SAFETY: 三个句柄都只借用不接管；`parent` 为空时 Win32 返回 NULL，由 `unwrap_or_default` 兜住。
    let next = unsafe { GetNextDlgTabItem(parent, Some(hwnd), false) }.unwrap_or_default();
    if !next.0.is_null() && next != hwnd {
        // SAFETY: `next` 来自 `GetNextDlgTabItem` 且已判非空、非自身；`SetFocus` 只改焦点，
        // 窗口失效时返回空句柄并被忽略。
        unsafe {
            let _ = SetFocus(Some(next));
        }
    }
}
