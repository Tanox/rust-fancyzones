//! 覆盖层绘制：色键背景与点击穿透窗口过程。
//! 分区底色/边框/编号的绘制在 `overlay_render`（与离屏像素探针共用同一段代码）。

use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::payloads;
use crate::fzcore::overlay_render::{paint_zones, KEY_COLOR};

static CLASS_READY: AtomicBool = AtomicBool::new(false);

/// 注册覆盖层窗口类；注册失败时保持未就绪，下次调用可重试。
pub(super) fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide("rust-fancyzones-zones-overlay");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(overlay_proc),
            hInstance: HINSTANCE(instance.0),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(name.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return false;
        }
        CLASS_READY.store(true, Ordering::Release);
        true
    }
}

pub(super) unsafe extern "system" fn overlay_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    let key = CreateSolidBrush(KEY_COLOR);
    FillRect(hdc, &rect, key);
    let _ = DeleteObject(key.into());

    let payload = {
        let map = payloads().lock().unwrap_or_else(|e| e.into_inner());
        map.get(&(hwnd.0 as isize)).map(|p| {
            (
                p.zones.clone(),
                p.highlighted.clone(),
                p.style.clone(),
                p.preview.clone(),
            )
        })
    };
    if let Some((zones, highlighted, style, preview)) = payload {
        paint_zones(hdc, &zones, &highlighted, &style);
        if let Some(preview) = preview {
            super::preview::paint_preview(hdc, &rect, &preview, style.dpi);
        }
    }
    let _ = EndPaint(hwnd, &ps);
}
