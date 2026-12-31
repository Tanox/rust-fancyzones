//! 卡片控件输入：命中、键盘导航、滚轮与滚动条、选中跟随与尺寸变化。
//! 由 `editor_cards.rs` 的窗口过程调用；不直接读配置、不写盘。

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{SetCursor, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32::{self, ScrollInfo};

use super::cards::{CardGridState, ID_CARDS, NOTIFY_ACTIVATE, NOTIFY_DELETE, NOTIFY_SELECT};
use super::cards_geom::{self as geom, Nav};

fn point(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam.0 & 0xFFFF) as u16 as i16 as i32,
        y: ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32,
    }
}

/// 控件 → 父窗口：只发 `WM_COMMAND(ID_CARDS, code)`，父窗口用 `cards::cursor/selected` 取下标。
fn notify(hwnd: HWND, code: u32) {
    let parent = unsafe { GetParent(hwnd) }.unwrap_or_default();
    if parent.0.is_null() {
        return;
    }
    unsafe {
        SendMessageW(
            parent,
            WM_COMMAND,
            Some(WPARAM(((code as usize) << 16) | ID_CARDS)),
            Some(LPARAM(hwnd.0 as isize)),
        );
    }
}

impl CardGridState {
    fn hit_at(&self, lparam: LPARAM) -> Option<usize> {
        geom::hit(&self.rects(), point(lparam), self.scroll)
    }

    /// 窗口尺寸变化：重算列数与滚动范围（`WM_SIZE` 由主窗口落位触发）。
    pub(super) fn on_resize(&mut self, hwnd: HWND) {
        let mut client = RECT::default();
        unsafe {
            let _ = GetClientRect(hwnd, &mut client);
        }
        self.view = client;
        self.cols = geom::cols_for(
            (client.right - client.left).max(1),
            self.scale,
        );
        self.sync_scroll(hwnd);
        w32::invalidate(hwnd);
    }

    /// 把卡片滚进视野（上下各留 8 逻辑像素余量）。
    pub(super) fn reveal(&mut self, hwnd: HWND, index: usize) {
        let Some(rc) = self.rects().get(index).copied() else {
            return;
        };
        let margin = geom::px(8.0, self.scale);
        let next = geom::ensure_visible(rc, self.scroll, self.view_h(), margin);
        let next = geom::clamp_scroll(next, self.content_h(), self.view_h());
        if next != self.scroll {
            self.scroll = next;
            self.sync_scroll(hwnd);
        }
    }

    fn scroll_by(&mut self, hwnd: HWND, delta: i32) {
        let next = geom::clamp_scroll(self.scroll + delta, self.content_h(), self.view_h());
        if next != self.scroll {
            self.scroll = next;
            self.sync_scroll(hwnd);
            w32::invalidate(hwnd);
        }
    }

    /// 单击：模板卡直接激活（新建），自定义卡只选中。
    pub(super) fn on_down(&mut self, hwnd: HWND, lparam: LPARAM) {
        unsafe {
            let _ = SetFocus(Some(hwnd));
        }
        let Some(index) = self.hit_at(lparam) else {
            w32::invalidate(hwnd);
            return;
        };
        self.cursor = Some(index);
        self.reveal(hwnd, index);
        if index < self.template_count {
            w32::invalidate(hwnd);
            notify(hwnd, NOTIFY_ACTIVATE);
            return;
        }
        self.selected = Some(index);
        w32::invalidate(hwnd);
        notify(hwnd, NOTIFY_SELECT);
    }

    /// 双击：任意卡都激活（模板新建 / 自定义套用），自定义卡先同步选中。
    pub(super) fn on_double_click(&mut self, hwnd: HWND, lparam: LPARAM) {
        let Some(index) = self.hit_at(lparam) else {
            return;
        };
        self.cursor = Some(index);
        if index >= self.template_count {
            self.selected = Some(index);
            notify(hwnd, NOTIFY_SELECT);
        }
        self.reveal(hwnd, index);
        w32::invalidate(hwnd);
        notify(hwnd, NOTIFY_ACTIVATE);
    }

    /// 悬停高亮与手形光标。
    pub(super) fn on_move(&mut self, hwnd: HWND, lparam: LPARAM) {
        let hit = self.hit_at(lparam);
        if self.hover != hit {
            self.hover = hit;
            w32::invalidate(hwnd);
        }
        let id = if hit.is_some() { IDC_HAND } else { IDC_ARROW };
        if let Ok(cursor) = unsafe { LoadCursorW(None, id) } {
            unsafe {
                let _ = SetCursor(Some(cursor));
            }
        }
    }

    pub(super) fn on_wheel(&mut self, hwnd: HWND, wparam: WPARAM) {
        let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
        let step = -(delta / 120) * geom::px(60.0, self.scale);
        self.scroll_by(hwnd, step);
    }

    pub(super) fn on_vscroll(&mut self, hwnd: HWND, wparam: WPARAM, lparam: LPARAM) {
        // lparam 非空表示来自子控件的滚动条，不是本控件自己的
        if lparam.0 != 0 {
            return;
        }
        let code = (wparam.0 & 0xFFFF) as i32;
        let line = geom::px(60.0, self.scale);
        let page = self.view_h();
        let target = if code == SB_LINEUP.0 {
            self.scroll - line
        } else if code == SB_LINEDOWN.0 {
            self.scroll + line
        } else if code == SB_PAGEUP.0 {
            self.scroll - page
        } else if code == SB_PAGEDOWN.0 {
            self.scroll + page
        } else if code == SB_TOP.0 {
            0
        } else if code == SB_BOTTOM.0 {
            self.max_scroll()
        } else if code == SB_THUMBTRACK.0 || code == SB_THUMBPOSITION.0 {
            let mut info = ScrollInfo {
                cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                f_mask: w32::SIF_TRACKPOS,
                ..Default::default()
            };
            unsafe {
                let _ = GetScrollInfo(
                    hwnd,
                    SB_VERT,
                    &mut info as *mut ScrollInfo as *mut SCROLLINFO,
                );
            }
            info.n_track_pos
        } else {
            self.scroll
        };
        self.scroll_by(hwnd, target - self.scroll);
    }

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
                notify(hwnd, NOTIFY_SELECT);
            }
            return;
        }
        match vk {
            0x0D | 0x20 => notify(hwnd, NOTIFY_ACTIVATE), // Enter / Space
            0x2E => notify(hwnd, NOTIFY_DELETE),          // Delete：父窗口二次确认
            0x21 => self.scroll_by(hwnd, -self.view_h()), // PageUp
            0x22 => self.scroll_by(hwnd, self.view_h()),  // PageDown
            0x09 => focus_next(hwnd),                     // Tab：控件自己吞了键，显式跳焦点
            _ => {}
        }
    }
}

fn focus_next(hwnd: HWND) {
    let parent = unsafe { GetParent(hwnd) }.unwrap_or_default();
    let next = unsafe { GetNextDlgTabItem(Some(parent), Some(hwnd), false) };
    if !next.0.is_null() && next != hwnd {
        unsafe {
            let _ = SetFocus(Some(next));
        }
    }
}
