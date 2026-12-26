//! 颜色样例块：保存当前颜色并绘制色块与边框。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32;

// ------------------------------------------------------------ 颜色样例块

pub(super) struct SwatchState {
    pub(super) color: COLORREF,
}

pub(super) fn swatch_set(hwnd: HWND, color: COLORREF) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SwatchState;
        if ptr.is_null() {
            return;
        }
        (*ptr).color = color;
    }
    w32::invalidate(hwnd);
}

pub(super) unsafe extern "system" fn swatch_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SwatchState;
    if crate::reentry::modal_active() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT if !ptr.is_null() => {
            let state = &*ptr;
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let brush = CreateSolidBrush(state.color);
            FillRect(hdc, &rect, brush);
            let _ = DeleteObject(brush.into());
            let border = CreateSolidBrush(COLORREF(0x00AA_AAAA));
            FrameRect(hdc, &rect, border);
            let _ = DeleteObject(border.into());
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY if !ptr.is_null() => {
            let _ = Box::from_raw(ptr);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
