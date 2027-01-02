//! 探针③（真实窗口）的 Win32 支撑：注册探针窗口类、创建不抢焦点的工具窗口与位置比对。

use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

/// 窗口位置比较容差（像素）：DWM 边框补偿与舍入允许的偏差。
pub(super) const TOLERANCE: i32 = 2;
/// 测试窗口尺寸；`WS_POPUP` 没有 `WS_SIZEBOX`，吸附时只移动位置不改变大小。
pub(super) const PROBE_SIZE: (i32, i32) = (160, 100);

static CLASS_READY: AtomicBool = AtomicBool::new(false);

/// # Safety
/// 由 Windows 在该类窗口的消息循环里调用；`hwnd` 是本类窗口，参数由系统给出。
unsafe extern "system" fn probe_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: 回调由系统在本类窗口的消息循环里调用，`hwnd`/参数都是系统给的；
    // 交回默认过程处理即可，不额外存取任何指针。
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// 注册探针窗口类（只注册一次）。
fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    // SAFETY: WNDCLASSW 全在栈上填好，lpszClassName 指向本栈帧宽串；RegisterClassW 只读不持有。
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide("rust-fancyzones-probe-window");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(probe_proc),
            hInstance: HINSTANCE(instance.0),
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

/// 创建探针用测试窗口（不抢焦点的工具窗口）；失败返回 `None`。
pub(super) fn create_test_window() -> Option<HWND> {
    if !ensure_class() {
        return None;
    }
    // SAFETY: class/title 是本栈帧宽串，实例句柄取自 GetModuleHandleW；失败由 .ok() 转成 None。
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return None;
        };
        let class = platform::wide("rust-fancyzones-probe-window");
        let title = platform::wide("rust-fancyzones-probe-window");
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP | WS_VISIBLE,
            0,
            0,
            PROBE_SIZE.0,
            PROBE_SIZE.1,
            None,
            None,
            Some(HINSTANCE(instance.0)),
            None,
        )
        .ok()
    }
}

/// 把窗口直接摆到指定屏幕矩形（不激活、不改 Z 序）。
pub(super) fn place(hwnd: HWND, rect: RECT) {
    // SAFETY: hwnd 来自 create_test_window；SWP_NOZORDER|SWP_NOACTIVATE 只挪位置，不改 Z 序也不改所有权。
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

/// 窗口左上角是否落在目标位置（容差内）。
pub(super) fn at_position(actual: RECT, target: RECT) -> bool {
    (actual.left - target.left).abs() <= TOLERANCE && (actual.top - target.top).abs() <= TOLERANCE
}

/// 矩形格式化为 `[l,t,r,b]` 便于日志核对。
pub(super) fn show(rect: RECT) -> String {
    format!(
        "[{},{},{},{}]",
        rect.left, rect.top, rect.right, rect.bottom
    )
}
