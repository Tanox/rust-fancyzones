//! 布局名标签窗口：类注册、窗口创建/隐藏与窗口过程。

use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::atomic_hwnd::AtomicHwnd;
use crate::platform;

/// 标签自绘窗口的计时器 id：到时自动隐藏。
pub(super) const TIMER_LABEL: usize = 1;

static CLASS_READY: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicHwnd = AtomicHwnd::new();

fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    // SAFETY: WNDCLASSW 与类名宽串都在本栈帧，RegisterClassW 只读取。
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide("rust-fancyzones-layout-name-label");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(label_proc),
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

/// 创建（或复用）标签窗口；返回句柄。
pub(super) fn window() -> Option<HWND> {
    if !ensure_class() {
        return None;
    }
    if let Some(existing) = WINDOW.get() {
        return Some(existing);
    }
    // SAFETY: class/title 是本栈帧宽串，实例句柄取自 GetModuleHandleW；失败返回 None。
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return None;
        };
        let class = platform::wide("rust-fancyzones-layout-name-label");
        let title = platform::wide("rust-fancyzones-layout-name-label");
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE;
        let Ok(hwnd) = CreateWindowExW(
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
        ) else {
            return None;
        };
        WINDOW.set(hwnd);
        Some(hwnd)
    }
}

/// 隐藏标签（切换到别处或退出时调用）。
pub fn hide() {
    let Some(hwnd) = WINDOW.get() else {
        return;
    };
    // SAFETY: hwnd 来自 WINDOW（本类窗口句柄），两个调用都只作用于它，不涉及外部指针。
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER_LABEL);
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

/// # Safety
/// 由 Windows 在该类窗口的消息循环里调用；`hwnd` 是本类窗口，参数由系统给出。
unsafe extern "system" fn label_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER if wparam.0 == TIMER_LABEL => {
            let _ = KillTimer(Some(hwnd), TIMER_LABEL);
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        WM_PAINT => {
            super::paint::paint(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
