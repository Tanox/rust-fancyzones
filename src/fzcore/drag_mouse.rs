//! 拖拽期间的全局鼠标钩子（`WH_MOUSE_LL`）：副鼠标键切换吸附、中键多选、
//! 滚轮切换布局；对齐上游 `MouseButtonsHook` 与 `DraggingState`。
//! 回调只投递消息（滚轮按需吞掉），实际状态修改与布局切换在消息循环里执行。

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, MSLLHOOKSTRUCT,
    WH_MOUSE_LL, WM_MBUTTONDOWN, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_XBUTTONDOWN,
};

use crate::atomic_hwnd::AtomicHwnd;

pub(crate) use crate::wm_app_ids::core::WM_APP_DRAG_MOUSE;

pub(crate) const KIND_SECONDARY: usize = 1;
pub(crate) const KIND_MIDDLE: usize = 2;
pub(crate) const KIND_WHEEL_UP: usize = 3;
pub(crate) const KIND_WHEEL_DOWN: usize = 4;
/// 修饰键状态变化（拖拽期间 Shift 按下/松开）：只需重算高亮，不改状态。
pub(crate) const KIND_REFRESH: usize = 5;

const WHEEL_DELTA: i32 = 120;

static HOOK: Mutex<isize> = Mutex::new(0);
static TARGET: AtomicHwnd = AtomicHwnd::new();
static WHEEL_ACC: AtomicI32 = AtomicI32::new(0);

/// 记录主消息窗口句柄（异步投递事件用）。
pub(super) fn set_target(hwnd: HWND) {
    TARGET.set(hwnd);
}

fn post(kind: usize) {
    // 钩子回调内是热路径：只判非 0，不额外做 IsWindow 系统调用
    let Some(target) = TARGET.get_unchecked() else {
        return;
    };
    // SAFETY: `target` 是本进程主窗口（`TARGET` 只在本进程写）；只投递自定义消息，
    // 两个参数都是整数，不跨进程传指针。
    unsafe {
        let _ = PostMessageW(Some(target), WM_APP_DRAG_MOUSE, WPARAM(kind), LPARAM(0));
    }
}

/// 当前拖拽状态下滚轮是否真的会切换布局（能切才吞滚轮）。
fn wheel_switches() -> bool {
    let guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
    match guard.as_ref() {
        Some(s) => s.snapping && s.settings.mouse_wheel_layout_switch && s.cycle_ids.len() >= 2,
        None => false,
    }
}

/// 请求主线程立即重算高亮（拖拽期间 Shift 按下/松开，光标未移动）。
pub(super) fn request_refresh() {
    post(KIND_REFRESH);
}

/// 主消息循环处理鼠标钩子投递的事件。
pub(super) fn on_message(kind: usize) {
    match kind {
        KIND_SECONDARY => toggle_mouse_state(false),
        KIND_MIDDLE => toggle_mouse_state(true),
        KIND_WHEEL_UP => super::drag_wheel::switch_layout(true),
        KIND_WHEEL_DOWN => super::drag_wheel::switch_layout(false),
        KIND_REFRESH => super::refresh_highlight(),
        _ => {}
    }
}

/// 副鼠标键/中键切换：更新会话状态后立即重算高亮（光标可能未移动）。
fn toggle_mouse_state(middle: bool) {
    {
        let mut guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
        let Some(session) = guard.as_mut() else {
            return;
        };
        if middle {
            if session.settings.mouse_middle_click_spanning_multiple_zones {
                session.middle = !session.middle;
            } else if session.settings.mouse_switch {
                session.secondary = !session.secondary;
            } else {
                return;
            }
        } else if session.settings.mouse_switch {
            session.secondary = !session.secondary;
        } else {
            return;
        }
    }
    super::drag_move::refresh();
}

/// 累积滚轮增量：高分辨率滚轮/触摸板的分包累积满一格（120）才切换；
/// 反向滚动清零未完成的一格。返回是否需要吞掉本事件。
fn wheel_step(delta: i32) -> bool {
    let mut acc = WHEEL_ACC.load(Ordering::SeqCst);
    if delta != 0 && acc != 0 && (delta < 0) != (acc < 0) {
        acc = 0;
    }
    acc = acc.saturating_add(delta);
    let mut handled = false;
    while acc.abs() >= WHEEL_DELTA {
        let up = acc > 0;
        if !wheel_switches() {
            // 不会发生切换：丢弃余量，别让之后的滚动被误触发
            acc = 0;
            break;
        }
        post(if up { KIND_WHEEL_UP } else { KIND_WHEEL_DOWN });
        handled = true;
        acc -= if up { WHEEL_DELTA } else { -WHEEL_DELTA };
    }
    WHEEL_ACC.store(acc, Ordering::SeqCst);
    handled
}

/// # Safety
///
/// 只由 `SetWindowsHookExW(WH_MOUSE_LL)` 按 `extern "system"` 约定回调；`lparam` 由系统给出并
/// 指向只读的 `MSLLHOOKSTRUCT`。`lparam.0` 为 0 时没有结构体可读，因此先判空再解引用。
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 {
        match wparam.0 as u32 {
            WM_RBUTTONDOWN | WM_XBUTTONDOWN => post(KIND_SECONDARY),
            WM_MBUTTONDOWN => post(KIND_MIDDLE),
            WM_MOUSEWHEEL => {
                let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
                // GET_WHEEL_DELTA_WPARAM：mouseData 高 16 位为有符号增量
                let delta = (info.mouseData >> 16) as i16 as i32;
                if delta != 0 && wheel_step(delta) {
                    return LRESULT(1);
                }
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// 拖拽开始时按需安装鼠标钩子；不满足条件时卸掉已有钩子。
pub(super) fn enable(active: bool) {
    if !active {
        disable();
        return;
    }
    let mut slot = HOOK.lock().unwrap_or_else(|e| e.into_inner());
    if *slot != 0 {
        return;
    }
    // SAFETY: 模块句柄是本进程的；`WH_MOUSE_LL` 是全局低层钩子，`0` 表示作用于所有线程，
    // 不需要把 DLL 注入别的进程。
    unsafe {
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return;
        };
        if let Ok(hook) =
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), Some(HINSTANCE(module.0)), 0)
        {
            *slot = hook.0 as isize;
            WHEEL_ACC.store(0, Ordering::SeqCst);
        }
    }
}

/// 卸下鼠标钩子并清零滚轮累积（拖拽结束/中止时调用）。
pub(super) fn disable() {
    WHEEL_ACC.store(0, Ordering::SeqCst);
    let raw = {
        let mut slot = HOOK.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::replace(&mut *slot, 0)
    };
    if raw != 0 {
        // SAFETY: `raw` 是本模块 `enable` 存下的钩子句柄，`swap` 保证只卸载一次；判 0 拦掉
        // 未安装时拿空句柄去 `UnhookWindowsHookEx`。
        unsafe {
            let _ = UnhookWindowsHookEx(HHOOK(raw as *mut c_void));
        }
    }
}
