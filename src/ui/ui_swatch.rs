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
    // SAFETY: 该指针由本模块创建时 `Box::into_raw` 存入、随窗口存活；这里先判空再写
    // `color`，不越出 `SwatchState` 的范围。
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SwatchState;
        if ptr.is_null() {
            return;
        }
        (*ptr).color = color;
    }
    w32::invalidate(hwnd);
}

/// # Safety
///
/// 窗口过程：只由系统在 `FZSwatch` 类窗口的消息循环里调用。`GWLP_USERDATA` 里的
/// `*mut SwatchState` 由创建方 `Box::into_raw` 放进来，`WM_DESTROY` 时在本过程里回收。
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
            crate::draw_util::fill_solid(hdc, &rect, state.color);
            // 描边随主题：浅色用原灰、暗色用调色板描边色
            let th = super::theme::palette();
            let edge = if th.dark { th.edge } else { 0x00AA_AAAA };
            crate::draw_util::frame_solid(hdc, &rect, COLORREF(edge));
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
