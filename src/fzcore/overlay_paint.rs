//! 覆盖层绘制：双缓冲 + 色键背景 + 点击穿透窗口过程。
//! 分区底色/边框/编号的绘制在 `overlay_render`（与离屏像素探针共用同一段代码）。

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::payloads;
use crate::fzcore::overlay_render::{paint_zones, KEY_COLOR};

static CLASS_READY: AtomicBool = AtomicBool::new(false);

/// 每个覆盖层窗口一块与客户区等大的内存位图（GDI 句柄按原始指针值存放以满足 `Send`）。
struct Surface {
    dc: isize,
    bitmap: isize,
    width: i32,
    height: i32,
}

static SURFACES: OnceLock<Mutex<HashMap<isize, Surface>>> = OnceLock::new();

fn surfaces() -> &'static Mutex<HashMap<isize, Surface>> {
    SURFACES.get_or_init(|| Mutex::new(HashMap::new()))
}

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
        WM_DESTROY => {
            free_surface(hwnd);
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
    compose_and_blit(hwnd, hdc, &rect);
    let _ = EndPaint(hwnd, &ps);
}

/// 整幅内容先在内存位图上画好，再一次性 `BitBlt` 到窗口。
/// 色键分层窗口逐笔绘制时每一笔都可能被合成一帧，半透明蓝块会「一帧消失一帧出现」。
unsafe fn compose_and_blit(hwnd: HWND, hdc: HDC, rect: &RECT) {
    let width = (rect.right - rect.left).max(1);
    let height = (rect.bottom - rect.top).max(1);
    let Some(buf) = surface_for(hwnd, width, height) else {
        return;
    };

    let key = CreateSolidBrush(KEY_COLOR);
    FillRect(buf, rect, key);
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
        paint_zones(buf, &zones, &highlighted, &style);
        if let Some(preview) = preview {
            super::preview::paint_preview(buf, rect, &preview, style.dpi);
        }
    }
    let _ = BitBlt(hdc, 0, 0, width, height, Some(buf), 0, 0, SRCCOPY);
}

/// 取（必要时重建）窗口的内存 DC；尺寸变化时按新尺寸重建位图。
unsafe fn surface_for(hwnd: HWND, width: i32, height: i32) -> Option<HDC> {
    let raw = hwnd.0 as isize;
    let mut map = surfaces().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(existing) = map.get(&raw) {
        if existing.width == width && existing.height == height {
            return Some(HDC(existing.dc as *mut c_void));
        }
    }
    free_surface_locked(&mut map, raw);

    let screen = GetDC(None);
    if screen.0.is_null() {
        return None;
    }
    let bitmap = CreateCompatibleBitmap(screen, width, height);
    let dc = CreateCompatibleDC(Some(screen));
    let _ = ReleaseDC(None, screen);
    if bitmap.0.is_null() || dc.0.is_null() {
        if !bitmap.0.is_null() {
            let _ = DeleteObject(bitmap.into());
        }
        if !dc.0.is_null() {
            let _ = DeleteDC(dc);
        }
        return None;
    }
    SelectObject(dc, bitmap.into());
    map.insert(
        raw,
        Surface {
            dc: dc.0 as isize,
            bitmap: bitmap.0 as isize,
            width,
            height,
        },
    );
    Some(dc)
}

unsafe fn free_surface(hwnd: HWND) {
    let mut map = surfaces().lock().unwrap_or_else(|e| e.into_inner());
    free_surface_locked(&mut map, hwnd.0 as isize);
}

/// 释放某个窗口的内存位图（调用方已持有 `SURFACES` 锁）。
unsafe fn free_surface_locked(map: &mut HashMap<isize, Surface>, raw: isize) {
    if let Some(surface) = map.remove(&raw) {
        let _ = DeleteDC(HDC(surface.dc as *mut c_void));
        let _ = DeleteObject(HBITMAP(surface.bitmap as *mut c_void).into());
    }
}
