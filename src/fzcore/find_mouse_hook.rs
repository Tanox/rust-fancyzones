//! 全局低层鼠标钩子（`WH_MOUSE_LL`）：只做轻量采样与阈值判定（纯内存计算 + 鼠标键位查询），
//! 判定成立后用 `PostMessageW` 投递给本体主窗口，窗口创建、GDI 绘制与计时器都在消息循环里做，
//! 避免在钩子回调里耗时导致被系统摘钩（`LowLevelHooksTimeout`）。

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, MSLLHOOKSTRUCT,
    WH_MOUSE_LL, WM_MOUSEMOVE,
};

use crate::atomic_hwnd::AtomicHwnd;

use super::detect::{scaled_threshold, Detector, TRAVEL_LOGICAL};

/// 左/右/中/X1/X2 五个鼠标键（任一按下期间不做晃动判定）。
const BUTTON_KEYS: [i32; 5] = [0x01, 0x02, 0x04, 0x05, 0x06];
/// 虚拟键：Esc（动画期间按住即提前淡出）。
const VK_ESCAPE: i32 = 0x1B;

/// 触发判定用的累计位移阈值（物理像素），按光标所在显示器 DPI 换算（`set_dpi`）。
static TRAVEL_PX: AtomicI32 = AtomicI32::new(TRAVEL_LOGICAL);
/// 钩子句柄（原始指针值，静态量只存 `isize` 以满足 `Send`）。
static HOOK: Mutex<isize> = Mutex::new(0);
/// 判定状态机；钩子回调里用 `try_lock` 取样，抢不到锁就跳过本次采样，绝不阻塞。
static DETECTOR: Mutex<Detector> = Mutex::new(Detector::new());
/// 主消息窗口句柄（触发消息的投递目标）。
static TARGET: AtomicHwnd = AtomicHwnd::new();

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

/// 左/右/中/X1/X2 任一键按下为真。
fn buttons_down() -> bool {
    BUTTON_KEYS.iter().any(|vk| key_down(*vk))
}

/// 按显示器 DPI 更新累计位移阈值：不同缩放率下的手感保持一致。
pub(super) fn set_dpi(dpi: u32) {
    TRAVEL_PX.store(scaled_threshold(dpi), Ordering::Relaxed);
}

/// Esc 是否被按住：动画计时器每帧轮询（避免为了提前收尾再加一个键盘钩子）。
pub(super) fn escape_down() -> bool {
    key_down(VK_ESCAPE)
}

/// 安装钩子（幂等）：已装时只刷新目标窗口，不重复挂钩也不重置判定状态。
/// 先装钩、成功后才写目标：失败分支不留悬空目标。
pub(super) fn install(target: HWND) -> bool {
    let mut slot = HOOK.lock().unwrap_or_else(|e| e.into_inner());
    if *slot != 0 {
        TARGET.set(target);
        return true;
    }
    unsafe {
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), Some(HINSTANCE(module.0)), 0) {
            Ok(hook) => {
                *slot = hook.0 as isize;
                // 新装钩子时清空旧判定状态，避免沿用上次的位移统计
                *DETECTOR.lock().unwrap_or_else(|e| e.into_inner()) = Detector::new();
                TARGET.set(target);
                true
            }
            Err(_) => false,
        }
    }
}

/// 卸下钩子并清空判定状态。
pub(super) fn uninstall() {
    let raw = {
        let mut slot = HOOK.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::replace(&mut *slot, 0)
    };
    if raw != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(HHOOK(raw as *mut c_void));
        }
    }
    *DETECTOR.lock().unwrap_or_else(|e| e.into_inner()) = Detector::new();
}

/// 投递触发消息（钩子回调里唯一的非内存操作）。
fn post_trigger() {
    // 钩子回调内是热路径：只判非 0，不额外做 IsWindow 系统调用
    let Some(target) = TARGET.get_unchecked() else {
        return;
    };
    unsafe {
        let _ = PostMessageW(Some(target), super::WM_APP_FIND_MOUSE, WPARAM(0), LPARAM(0));
    }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 && wparam.0 as u32 == WM_MOUSEMOVE {
        let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let now = GetTickCount64();
        let threshold = TRAVEL_PX.load(Ordering::Relaxed);
        let fired = match DETECTOR.try_lock() {
            Ok(mut detector) => detector.on_move(now, info.pt.x, buttons_down(), threshold),
            // 主线程正持有判定锁（装/卸钩子）：跳过本次采样
            Err(_) => false,
        };
        if fired {
            post_trigger();
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

#[cfg(test)]
#[path = "find_mouse_hook_tests.rs"]
mod tests;
