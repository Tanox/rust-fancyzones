//! 提权警告气泡的绘制、定位与「不再提示」按钮创建。

use std::ffi::c_void;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::{Bubble, BTN_H, BTN_W, ID_NO_MORE, PAD};

/// 定位到任务栏上方右下角；任务栏隐藏或不可用时退回屏幕右下角。
pub(super) unsafe fn anchor(w: i32, h: i32) -> (i32, i32) {
    let rect = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null())
        .ok()
        .and_then(|taskbar| {
            let mut r = RECT::default();
            GetWindowRect(taskbar, &mut r).ok().map(|_| r)
        })
        .unwrap_or_default();
    let right = if rect.right > 0 {
        rect.right
    } else {
        GetSystemMetrics(SM_CXSCREEN)
    };
    let bottom = if rect.top > 0 {
        rect.top
    } else {
        GetSystemMetrics(SM_CYSCREEN)
    };
    (right - w - 12, bottom - h - 12)
}

/// 创建并定位「不再提示」按钮。
pub(super) unsafe fn create_button(hwnd: HWND, bubble: &mut Bubble) {
    let pad = (PAD as f32 * bubble.scale).round() as i32;
    let bw = (BTN_W as f32 * bubble.scale).round() as i32;
    let bh = (BTN_H as f32 * bubble.scale).round() as i32;
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    let inst = HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0);
    bubble.btn = p::child_window(
        hwnd,
        w!("BUTTON"),
        i18n::t("elevated_warn_dismiss"),
        WS_TABSTOP.0 | w32::BS_PUSHBUTTON,
        0,
        ID_NO_MORE,
        inst,
    );
    p::set_font(bubble.btn, bubble.font);
    let _ = SetWindowPos(
        bubble.btn,
        None,
        rect.right - pad - bw,
        rect.bottom - pad - bh,
        bw,
        bh,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
}

/// 信息气泡底色（与系统提示配色一致）。
pub(super) unsafe fn erase_background(hwnd: HWND, wparam: WPARAM) -> LRESULT {
    let hdc = HDC(wparam.0 as *mut c_void);
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    FillRect(
        hdc,
        &rect,
        HBRUSH((COLOR_INFOBK.0 as isize + 1) as *mut c_void),
    );
    LRESULT(1)
}

/// 绘制标题与自动换行的正文。
pub(super) unsafe fn paint(hwnd: HWND, bubble: &Bubble) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let pad = (PAD as f32 * bubble.scale).round() as i32;
    let mut area = RECT::default();
    let _ = GetClientRect(hwnd, &mut area);
    area.left += pad;
    area.top += pad;
    area.right -= pad;
    area.bottom -= pad;
    let old = SelectObject(hdc, bubble.bold.into());
    let _ = SetBkMode(hdc, TRANSPARENT);
    let _ = SetTextColor(hdc, COLORREF(GetSysColor(COLOR_INFOTEXT)));
    let mut title = p::wide(&bubble.title);
    DrawTextW(
        hdc,
        &mut title,
        &mut area,
        DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
    );
    area.top += (30.0 * bubble.scale).round() as i32;
    // 正文避开底部按钮区，避免自动换行文字压到按钮上
    area.bottom -= (BTN_H as f32 * bubble.scale).round() as i32 + 8;
    SelectObject(hdc, bubble.font.into());
    let mut body = p::wide(&bubble.body);
    DrawTextW(
        hdc,
        &mut body,
        &mut area,
        DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
    );
    SelectObject(hdc, old);
    let _ = EndPaint(hwnd, &ps);
}
