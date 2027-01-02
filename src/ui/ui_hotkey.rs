//! 热键输入框：捕获按键组合、绘制与焦点处理。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::hotkey::Hotkey;
use crate::i18n;
use crate::w32;

use super::WM_DIRTY;

// ------------------------------------------------------------ 热键框

pub(super) struct HotkeyState {
    pub(super) hotkey: Hotkey,
    pub(super) capturing: bool,
    pub(super) font: HFONT,
}

pub(super) fn hotkey_state(hwnd: HWND) -> &'static mut HotkeyState {
    // SAFETY: 指针由 `ui_form_hotkey_field` 创建热键控件时 `Box::into_raw` 存入、
    // `FZHotkey` 的 `WM_DESTROY` 回收；生命周期与窗口一致，故标 `'static` 只在该窗口内使用。
    unsafe { &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyState) }
}

pub(super) fn hotkey_get(hwnd: HWND) -> Hotkey {
    if hwnd.0.is_null() {
        return Hotkey::default();
    }
    hotkey_state(hwnd).hotkey
}

fn modifier_down(vk: i32) -> bool {
    // SAFETY: 无指针入参，只读按键高位（0x8000 = 当前按下）；Win 键不在键盘消息修饰位里，
    // 只能这样查。
    unsafe { GetAsyncKeyState(vk) as u16 & 0x8000 != 0 }
}

/// # Safety
///
/// 窗口过程：只由系统在 `FZHotkey` 类窗口的消息循环里调用；`GWLP_USERDATA` 里的
/// `*mut HotkeyState` 由创建方放入、`WM_DESTROY` 回收。
pub(super) unsafe extern "system" fn hotkey_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyState;
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_LBUTTONDOWN => {
            state.capturing = true;
            let _ = SetFocus(Some(hwnd));
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_SETFOCUS => {
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            state.capturing = false;
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN if state.capturing => {
            let vk = wparam.0 as i32;
            if vk == 0 || (0x10..=0x12).contains(&vk) || vk == 0x5B || vk == 0x5C {
                w32::invalidate(hwnd);
                return LRESULT(0);
            }
            // Win 键不在按键消息的修饰位里，只能查实时键盘状态
            state.hotkey = Hotkey {
                win: modifier_down(0x5B) || modifier_down(0x5C),
                ctrl: modifier_down(0x11),
                alt: modifier_down(0x12),
                shift: modifier_down(0x10),
                code: vk,
            };
            state.capturing = false;
            w32::invalidate(hwnd);
            w32::post(GetParent(hwnd).unwrap_or_default(), WM_DIRTY, 0, 0);
            LRESULT(0)
        }
        WM_GETDLGCODE => LRESULT(4), // DLGC_WANTALLKEYS
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);

            let th = super::theme::palette();
            crate::draw_util::fill_solid(hdc, &rect, COLORREF(th.field));

            let border_color = if state.capturing {
                if th.dark {
                    th.accent
                } else {
                    0x00D7_7800
                }
            } else if th.dark {
                th.edge
            } else {
                0x00AA_AAAA
            };
            crate::draw_util::frame_solid(hdc, &rect, COLORREF(border_color));

            let text = if state.capturing {
                i18n::t("hotkey_capturing").to_string()
            } else {
                state.hotkey.describe()
            };
            let mut inner = rect;
            inner.left += 6;
            inner.right -= 6;
            let mut buf: Vec<u16> = text.encode_utf16().collect();

            let _ = SetBkMode(hdc, TRANSPARENT);
            let gray = state.hotkey.code == 0 && !state.capturing;
            let color = if gray {
                if th.dark {
                    th.muted
                } else {
                    0x0060_6060
                }
            } else if th.dark {
                th.text
            } else {
                0
            };
            let _ = SetTextColor(hdc, COLORREF(color));
            let old = SelectObject(hdc, state.font.into());
            DrawTextW(
                hdc,
                &mut buf,
                &mut inner,
                w32::draw_text_format(
                    w32::DT_LEFT | w32::DT_VCENTER | w32::DT_SINGLELINE | w32::DT_END_ELLIPSIS,
                ),
            );
            SelectObject(hdc, old);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = Box::from_raw(ptr);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
