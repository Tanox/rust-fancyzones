//! 卡片控件鼠标与滚动输入：命中、悬停、滚轮、滚动条、选中跟随与尺寸变化。
//! 键盘见 `editor_cards_keys.rs`；由 `editor_cards.rs` 的窗口过程调用。

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32::{self, ScrollInfo};

use super::cards::{CardGridState, ID_CARDS, NOTIFY_ACTIVATE, NOTIFY_SELECT};
use super::cards_geom as geom;

fn point(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam.0 & 0xFFFF) as u16 as i16 as i32,
        y: ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32,
    }
}

/// 控件 → 父窗口：只发 `WM_COMMAND(ID_CARDS, code)`，父窗口用 `cards_api::cursor/selected` 取下标。
pub(super) fn notify(hwnd: HWND, code: u32) {
    // SAFETY: `hwnd` 是本类控件窗口；取不到父窗口时返回 NULL，由 `unwrap_or_default` 兜住。
    let parent = unsafe { GetParent(hwnd) }.unwrap_or_default();
    if parent.0.is_null() {
        return;
    }
    // SAFETY: `parent` 已判非空；`WM_COMMAND` 参数是整数与句柄值，无指针入参，
    // 父窗口过程同步处理后即返回。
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
        // SAFETY: `client` 是本帧栈变量出参，`hwnd` 在 `WM_SIZE` 处理期间有效。
        unsafe {
            let _ = GetClientRect(hwnd, &mut client);
        }
        self.view = client;
        self.cols = geom::cols_for((client.right - client.left).max(1), self.scale);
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

    pub(super) fn scroll_by(&mut self, hwnd: HWND, delta: i32) {
        let next = geom::clamp_scroll(self.scroll + delta, self.content_h(), self.view_h());
        if next != self.scroll {
            self.scroll = next;
            self.sync_scroll(hwnd);
            w32::invalidate(hwnd);
        }
    }

    /// 单击：模板卡直接激活（新建），自定义卡只选中。
    pub(super) fn on_down(&mut self, hwnd: HWND, lparam: LPARAM) {
        // SAFETY: `hwnd` 是收到鼠标消息的控件窗口；`SetFocus` 只改焦点，失败被忽略。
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
        // SAFETY: 光标资源由系统持有、不归本进程释放；失败走 `Err` 分支跳过。
        if let Ok(cursor) = unsafe { LoadCursorW(None, id) } {
            // SAFETY: `cursor` 来自上面的 `LoadCursorW`，是系统资源句柄，只借用不接管。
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
            // SAFETY: `info` 的 `cb_size` 已按结构体大小填好，本帧栈变量出参；`hwnd` 有效。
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
}
