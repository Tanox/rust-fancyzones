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
    // SAFETY: 只注册窗口类——`lpszClassName` 指向本栈帧的 `name`，活到 `RegisterClassW` 返回；
    // `hInstance` 是本进程模块句柄，`overlay_proc` 与本函数同属本模块。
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

/// # Safety
///
/// 只由 `RegisterClassW` 注册的窗口类按 `extern "system"` 约定调用；`hwnd` 是本模块创建的
/// 覆盖层窗口，消息参数由 USER32 给出，不需要额外校验。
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

/// # Safety
///
/// `hwnd` 是覆盖层窗口，且只在 `overlay_proc` 的 `WM_PAINT` 分支调用（`BeginPaint`/`EndPaint` 成对）。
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
///
/// # Safety
///
/// `hdc` 必须是 `paint` 里 `BeginPaint` 得到的窗口 DC，`rect` 是同一窗口的客户区。
unsafe fn compose_and_blit(hwnd: HWND, hdc: HDC, rect: &RECT) {
    let width = (rect.right - rect.left).max(1);
    let height = (rect.bottom - rect.top).max(1);
    let Some(buf) = surface_for(hwnd, width, height) else {
        return;
    };

    crate::draw_util::fill_solid(buf, rect, KEY_COLOR);

    let payload = {
        let map = payloads().lock().unwrap_or_else(|e| e.into_inner());
        // 只取一次引用计数：整份负载（分区表/高亮/样式/预览）不再逐帧拷贝
        map.get(&(hwnd.0 as isize)).cloned()
    };
    if let Some(payload) = payload {
        paint_zones(buf, &payload.zones, &payload.highlighted, &payload.style);
        if let Some(preview) = payload.preview.as_ref() {
            super::preview::paint_preview(buf, rect, preview, payload.style.dpi);
        }
    }
    let _ = BitBlt(hdc, 0, 0, width, height, Some(buf), 0, 0, SRCCOPY);
}

/// 取（必要时重建）窗口的内存 DC；尺寸变化时按新尺寸重建位图。
/// # Safety
///
/// `hwnd` 是本模块创建的覆盖层窗口；返回的 HDC 归 `SURFACES` 缓存所有，调用方不得释放。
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

/// # Safety
///
/// `hwnd` 是正在销毁的覆盖层窗口；调用方不得已持有 `SURFACES` 锁（本函数内部自己加锁）。
unsafe fn free_surface(hwnd: HWND) {
    let mut map = surfaces().lock().unwrap_or_else(|e| e.into_inner());
    free_surface_locked(&mut map, hwnd.0 as isize);
}

/// 释放某个窗口的内存位图（调用方已持有 `SURFACES` 锁）。
/// # Safety
///
/// 调用方必须已持有 `SURFACES` 锁；`raw` 是该窗口的缓存键，释放后对应 DC 与位图不得再用。
unsafe fn free_surface_locked(map: &mut HashMap<isize, Surface>, raw: isize) {
    if let Some(surface) = map.remove(&raw) {
        let _ = DeleteDC(HDC(surface.dc as *mut c_void));
        let _ = DeleteObject(HBITMAP(surface.bitmap as *mut c_void).into());
    }
}
