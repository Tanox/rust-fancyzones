//! 滚动容器与滑块滚轮转发：处理滚动条、滚轮、通知转交与子控件配色。

use std::ffi::c_void;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32::{self, ScrollInfo};

use super::{Form, WM_DIRTY};

// ------------------------------------------------------------ 滚动容器

/// # Safety
///
/// 窗口过程：只由系统在 `FZScroll` 类窗口的消息循环里调用；`GWLP_USERDATA` 里的
/// `Box<Form>` 由主窗体持有，本过程只借用。
pub(super) unsafe extern "system" fn scroll_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = GetParent(hwnd).unwrap_or_default();
    let form_ptr = GetWindowLongPtrW(parent, GWLP_USERDATA) as *mut Form;
    if crate::reentry::modal_active() || form_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let form = &mut *form_ptr;

    match msg {
        WM_VSCROLL => {
            // lparam 非空表示来自子控件（列表/多行编辑）的滚动条，不是容器自身，不能替它滚页面
            if lparam.0 != 0 {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let code = (wparam.0 & 0xFFFF) as i32;
            let line = form.px(28);
            let page = form.pane.view_h;
            if code == SB_LINEUP.0 {
                form.scroll_by(-line);
            } else if code == SB_LINEDOWN.0 {
                form.scroll_by(line);
            } else if code == SB_PAGEUP.0 {
                form.scroll_by(-page);
            } else if code == SB_PAGEDOWN.0 {
                form.scroll_by(page);
            } else if code == SB_THUMBTRACK.0 || code == SB_THUMBPOSITION.0 {
                let mut info = ScrollInfo {
                    cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                    f_mask: w32::SIF_TRACKPOS,
                    ..Default::default()
                };
                let _ = GetScrollInfo(
                    hwnd,
                    SB_VERT,
                    &mut info as *mut ScrollInfo as *mut SCROLLINFO,
                );
                let target = info.n_track_pos;
                form.scroll_by(target - form.pane.scroll_y);
            } else if code == SB_TOP.0 {
                form.scroll_by(-form.pane.content_h);
            } else if code == SB_BOTTOM.0 {
                form.scroll_by(form.pane.content_h);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            // 光标悬停在列表/多行编辑等可滚动子控件上时交还给子控件自己滚动
            if let Some(child) = wheel_child(hwnd, form) {
                SendMessageW(child, WM_MOUSEWHEEL, Some(wparam), Some(lparam));
                return LRESULT(0);
            }
            let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            let notches = delta / 120;
            let step = -notches * form.px(60);
            form.scroll_by(step);
            LRESULT(0)
        }
        // 子控件都挂在滚动容器下，按钮/编辑框/列表的通知先到容器，必须转交窗体处理
        WM_COMMAND | WM_NOTIFY | WM_HSCROLL | WM_DIRTY | WM_DRAWITEM => {
            SendMessageW(parent, msg, Some(wparam), Some(lparam))
        }
        WM_CTLCOLORSTATIC => {
            // 用不透明底色：列表表头也是走这个消息，透明模式会把下面一行的文字透出来。
            let hdc = HDC(wparam.0 as *mut c_void);
            let th = super::theme::palette();
            let _ = SetBkMode(hdc, OPAQUE);
            let _ = SetBkColor(hdc, COLORREF(th.group));
            let _ = SetTextColor(hdc, COLORREF(th.text));
            LRESULT(super::theme::group_brush().0 as isize)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let th = super::theme::palette();
            let _ = SetBkMode(hdc, OPAQUE);
            let _ = SetBkColor(hdc, COLORREF(th.field));
            let _ = SetTextColor(hdc, COLORREF(th.text));
            LRESULT(super::theme::field_brush().0 as isize)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// 光标下的可滚动子控件（列表 / 多行编辑 / 显示器下拉），不在其上时返回 None。
/// # Safety
///
/// 只做系统查询（`GetCursorPos` / `WindowFromPoint` / `GetParent`），`form` 只被读；
/// 调用方须保证 `form` 与本函数所在窗口同属一个线程。
unsafe fn wheel_child(hwnd: HWND, form: &Form) -> Option<HWND> {
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let target = WindowFromPoint(pt);
    if target.0.is_null() || target == hwnd {
        return None;
    }
    let mut cur = target;
    for _ in 0..4 {
        if cur == form.inputs.list || cur == form.inputs.monitor_list {
            return Some(cur);
        }
        let parent = GetParent(cur).unwrap_or_default();
        if parent == hwnd || parent.0.is_null() {
            break;
        }
        cur = parent;
    }
    None
}

/// # Safety
///
/// 窗口过程：只由系统在滚动条跟踪窗口的消息循环里调用；`GWLP_USERDATA` 里的
/// 窗体指针由主窗体持有，本过程只借用。
pub(super) unsafe extern "system" fn track_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_MOUSEWHEEL {
        // 原生 TrackBar 会把滚轮当成改值，转交给滚动容器
        let parent = GetParent(hwnd).unwrap_or_default();
        SendMessageW(parent, WM_MOUSEWHEEL, Some(wparam), Some(lparam));
        return LRESULT(0);
    }
    let old = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if old != 0 {
        let proc: WNDPROC = std::mem::transmute(old);
        return CallWindowProcW(proc, hwnd, msg, wparam, lparam);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

impl Form {
    pub(super) fn scroll_by(&mut self, delta: i32) {
        let max = (self.pane.content_h - self.pane.view_h).max(0);
        let next = (self.pane.scroll_y + delta).clamp(0, max);
        if next != self.pane.scroll_y {
            self.pane.scroll_y = next;
            self.layout();
        }
    }
}
