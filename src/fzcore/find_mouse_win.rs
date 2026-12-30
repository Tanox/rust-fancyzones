//! 放大指针覆盖层窗口：类注册、创建/复用、隐藏/销毁与分层呈现（`UpdateLayeredWindow`）。
//! 窗口为 `WS_POPUP` + `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW |
//! WS_EX_NOACTIVATE`：点击穿透、不抢焦点、不进任务栏与 Alt-Tab、不拦截任何输入。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC, AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::canvas::Canvas;
use super::geom::Geometry;

const CLASS_NAME: &str = "rust-fancyzones-find-mouse";

static CLASS_READY: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicIsize = AtomicIsize::new(0);

fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide(CLASS_NAME);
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

fn existing() -> Option<HWND> {
    let raw = WINDOW.load(Ordering::Acquire);
    if raw == 0 {
        return None;
    }
    let hwnd = HWND(raw as *mut c_void);
    unsafe { IsWindow(Some(hwnd)).as_bool().then_some(hwnd) }
}

/// 取（首次则创建）覆盖层窗口：全程只有一个实例，重复触发复用同一窗口，不叠加窗口。
pub(super) fn ensure_window() -> Option<HWND> {
    if let Some(hwnd) = existing() {
        return Some(hwnd);
    }
    if !ensure_class() {
        return None;
    }
    unsafe {
        let instance = GetModuleHandleW(PCWSTR::null()).ok()?;
        let class = platform::wide(CLASS_NAME);
        let title = platform::wide("rust-fancyzones-find-mouse");
        let ex =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(
            ex,
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(HINSTANCE(instance.0)),
            None,
        )
        .ok()?;
        WINDOW.store(hwnd.0 as isize, Ordering::Release);
        Some(hwnd)
    }
}

/// 使用（或复用）覆盖层窗口句柄（不创建）。
pub(super) fn window() -> Option<HWND> {
    existing()
}

/// 隐藏覆盖层（动画结束或关闭开关时调用；窗口保留待下次复用）。
pub(super) fn hide() {
    if let Some(hwnd) = existing() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

/// 销毁覆盖层窗口（进程退出时调用，彻底释放窗口资源）。
pub(super) fn destroy() {
    let raw = WINDOW.swap(0, Ordering::AcqRel);
    if raw == 0 {
        return;
    }
    unsafe {
        let _ = DestroyWindow(HWND(raw as *mut c_void));
    }
}

/// 逐帧呈现：把画布按 32 位预乘 alpha 贴到 `geo` 指定的屏幕位置并设置尺寸。
/// 位置与尺寸由 `geo` 决定（虚拟屏坐标，可为负）。分层窗口创建时不带 `WS_VISIBLE`，
/// 且 `hide()` 之后窗口会回到不可见状态——只有可见窗口才会呈现 `UpdateLayeredWindow`
/// 的内容，所以每帧先确认可见（`SW_SHOWNOACTIVATE` 幂等、不抢焦点、不激活）。
pub(super) fn present(hwnd: HWND, geo: &Geometry, canvas: &Canvas) {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        let screen = GetDC(None);
        let dst = POINT { x: geo.x, y: geo.y };
        let size = SIZE {
            cx: geo.width,
            cy: geo.height,
        };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            Some(screen),
            Some(&dst),
            Some(&size),
            Some(canvas.dc()),
            Some(&src),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        ReleaseDC(None, screen);
    }
}

unsafe extern "system" fn overlay_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        // 点击穿透 + 永不激活：覆盖层不参与鼠标命中与焦点
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
