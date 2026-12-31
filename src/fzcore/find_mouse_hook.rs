//! 全局低层鼠标钩子（`WH_MOUSE_LL`）：只做轻量采样与阈值判定（纯内存计算 + 鼠标键位查询），
//! 判定成立后用 `PostMessageW` 投递给本体主窗口，窗口创建、GDI 绘制与计时器都在消息循环里做，
//! 避免在钩子回调里耗时导致被系统摘钩（`LowLevelHooksTimeout`）。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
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
pub(super) static HOOK: Mutex<isize> = Mutex::new(0);
/// 判定状态机；钩子回调里用 `try_lock` 取样，抢不到锁就跳过本次采样，绝不阻塞。
static DETECTOR: Mutex<Detector> = Mutex::new(Detector::new());
/// 主消息窗口句柄（触发消息的投递目标）。
pub(super) static TARGET: AtomicHwnd = AtomicHwnd::new();
/// 动画是否进行中：激活时才记录坐标并投递光标跟随消息（平时不增加鼠标消息开销）。
static TRACKING: AtomicBool = AtomicBool::new(false);
/// 最新光标坐标（打包：高 32 位 `x`、低 32 位 `y`；仅 `TRACKING` 时有效）。
static POINT: AtomicU64 = AtomicU64::new(0);
/// 跟随消息是否已在队列里（合并投递：高频移动时队列里最多一条，不刷屏消息队列）。
static PENDING: AtomicBool = AtomicBool::new(false);

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

/// 左/右/中/X1/X2 任一键按下为真。
fn buttons_down() -> bool {
    BUTTON_KEYS.iter().any(|vk| key_down(*vk))
}

/// 按显示器 DPI 更新累计位移阈值：不同缩放率下的手感保持一致。
pub(in crate::fzcore) fn set_dpi(dpi: u32) {
    TRAVEL_PX.store(scaled_threshold(dpi), Ordering::Relaxed);
}

/// Esc 是否被按住：动画计时器每帧轮询（避免为了提前收尾再加一个键盘钩子）。
pub(in crate::fzcore) fn escape_down() -> bool {
    key_down(VK_ESCAPE)
}

/// 安装钩子（幂等）：已装时只刷新目标窗口，不重复挂钩也不重置判定状态。
/// 先装钩、成功后才写目标：失败分支不留悬空目标。
pub(in crate::fzcore) fn install(target: HWND) -> bool {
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

/// 钩子是否处于已安装状态（探针幂等校验用）。
pub(in crate::fzcore) fn is_installed() -> bool {
    *HOOK.lock().unwrap_or_else(|e| e.into_inner()) != 0
}

/// 卸下钩子并清空判定状态。
pub(in crate::fzcore) fn uninstall() {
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

/// 光标跟随开关：动画开始置真、结束置假；关闭时清掉待处理标记。
pub(in crate::fzcore) fn set_tracking(active: bool) {
    TRACKING.store(active, Ordering::Relaxed);
    if !active {
        PENDING.store(false, Ordering::Relaxed);
    }
}

/// 把坐标打包成一个原子量（`x` 在高 32 位、`y` 在低 32 位），保证读写不撕裂。
fn pack_point(x: i32, y: i32) -> u64 {
    ((x as u32 as u64) << 32) | y as u32 as u64
}

/// 记录最新光标坐标（只写原子量，钩子回调内不做重活）。
fn latch_point(x: i32, y: i32) {
    POINT.store(pack_point(x, y), Ordering::Relaxed);
}

/// 动画期间钩子写入的最新坐标；未跟踪时为 `None`。
pub(in crate::fzcore) fn cursor_point() -> Option<(i32, i32)> {
    if !TRACKING.load(Ordering::Relaxed) {
        return None;
    }
    let raw = POINT.load(Ordering::Relaxed);
    Some(((raw >> 32) as u32 as i32, raw as u32 as i32))
}

/// 置待处理标记并投递光标跟随消息：只有从「未排队」翻成「已排队」的那次才真正 `PostMessageW`。
fn post_cursor() {
    if PENDING.swap(true, Ordering::AcqRel) {
        return;
    }
    // 钩子回调内是热路径：只判非 0，不额外做 IsWindow 系统调用
    let Some(target) = TARGET.get_unchecked() else {
        PENDING.store(false, Ordering::Relaxed);
        return;
    };
    unsafe {
        let _ = PostMessageW(
            Some(target),
            super::WM_APP_FIND_MOUSE_CURSOR,
            WPARAM(0),
            LPARAM(0),
        );
    }
}

/// 主窗口收到跟随消息：清掉待处理标记并返回当前坐标（未跟踪时 `None`）。
pub(in crate::fzcore) fn take_cursor_point() -> Option<(i32, i32)> {
    PENDING.store(false, Ordering::Release);
    cursor_point()
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 && wparam.0 as u32 == WM_MOUSEMOVE {
        let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        // 放大动画进行中：记录最新坐标并合并投递跟随消息，让覆盖层立刻跟手
        if TRACKING.load(Ordering::Relaxed) {
            latch_point(info.pt.x, info.pt.y);
            post_cursor();
        }
        let now = GetTickCount64();
        health::note_mouse_move(now, info.pt.x, info.pt.y);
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

#[path = "find_mouse_hook_health.rs"]
pub(super) mod health;

#[cfg(test)]
#[path = "find_mouse_hook_tests.rs"]
mod tests;
