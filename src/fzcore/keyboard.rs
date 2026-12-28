//! 全局低层键盘钩子（`WH_KEYBOARD_LL`）：编辑器热键、布局热键、
//! 同分区窗口切换热键与 `Win+方向键` 键盘吸附。
//!
//! 钩子回调只做纯内存判定并投递消息，重磁盘 I/O 与窗口操作移至隐藏窗口的
//! 消息循环异步执行，避免超过 `LowLevelHooksTimeout` 被系统静默摘钩。

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx, KBDLLHOOKSTRUCT,
    WH_KEYBOARD_LL, WM_APP, WM_KEYDOWN, WM_SYSKEYDOWN,
};

use super::{commands, drag, editor, state};

#[path = "keyboard_match.rs"]
mod keyboard_match;
use keyboard_match::{classify, is_quick_layout, is_snap_chord, matches};

/// 主消息窗口异步处理按键的消息号（`wParam` = 虚拟键码，`lParam` = 修饰键位掩码）。
pub(super) const WM_APP_KB_KEY: u32 = WM_APP + 3;

const MOD_WIN: u32 = 1;
const MOD_CTRL: u32 = 2;
const MOD_ALT: u32 = 4;
const MOD_SHIFT: u32 = 8;

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

/// 采集按键按下瞬间的修饰键状态，随消息一起传给异步处理，避免时序漂移。
fn modifier_bits() -> u32 {
    let mut bits = 0;
    if key_down(0x5B) || key_down(0x5C) {
        bits |= MOD_WIN;
    }
    if key_down(0x11) {
        bits |= MOD_CTRL;
    }
    if key_down(0x12) {
        bits |= MOD_ALT;
    }
    if key_down(0x10) {
        bits |= MOD_SHIFT;
    }
    bits
}

/// 主消息循环里执行具体热键动作（此上下文可安全读盘与操作窗口）。
pub(super) fn on_key_message(vk: u32, mods: u32) {
    let snap = state::hook_snapshot();
    let settings = &snap.settings;
    let hotkeys = &snap.layout_hotkeys;
    if matches(&settings.editor_hotkey, vk, mods) {
        editor::toggle();
        return;
    }
    if settings.window_switching && !drag::is_active() {
        if matches(&settings.next_tab_hotkey, vk, mods) {
            let _ = commands::cycle_windows(false);
            return;
        }
        if matches(&settings.prev_tab_hotkey, vk, mods) {
            let _ = commands::cycle_windows(true);
            return;
        }
    }
    if settings.quick_layout_switch && is_quick_layout(vk, mods) {
        let digit = (vk - 0x30) as i32;
        if let Some((_, uuid)) = hotkeys.iter().find(|(key, _)| *key == digit) {
            let _ = commands::apply_layout_hotkey(uuid);
            return;
        }
    }
    if settings.override_snap_hotkeys
        && !drag::is_active()
        && is_snap_chord(vk, mods, settings.move_windows_based_on_position)
    {
        let _ = commands::snap_by_keyboard(vk, settings.move_window_across_monitors);
    }
}

unsafe extern "system" fn kb_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0
        && lparam.0 != 0
        && (wparam.0 == WM_KEYDOWN as usize || wparam.0 == WM_SYSKEYDOWN as usize)
    {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let target = HOOK_TARGET.load(Ordering::SeqCst);
        if target != 0 {
            let mods = modifier_bits();
            if let Some(swallow) = classify(info.vkCode, mods) {
                let _ = PostMessageW(
                    Some(HWND(target as *mut std::ffi::c_void)),
                    WM_APP_KB_KEY,
                    WPARAM(info.vkCode as usize),
                    LPARAM(mods as isize),
                );
                if swallow {
                    return LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// 安装全局键盘钩子；需在消息循环所在线程调用，并传入主消息窗口句柄。
pub fn install(target: HWND) -> bool {
    unsafe {
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        match SetWindowsHookExW(WH_KEYBOARD_LL, Some(kb_proc), Some(HINSTANCE(module.0)), 0) {
            Ok(hook) => {
                *HOOK.lock().unwrap_or_else(|e| e.into_inner()) = hook.0 as isize;
                HOOK_TARGET.store(target.0 as isize, Ordering::SeqCst);
                true
            }
            Err(_) => false,
        }
    }
}

/// 存原始指针值（`HHOOK` 非 `Send`，静态量只存 `isize`）
static HOOK: std::sync::Mutex<isize> = std::sync::Mutex::new(0);
static HOOK_TARGET: AtomicIsize = AtomicIsize::new(0);

pub fn uninstall() {
    let raw = {
        let mut guard = HOOK.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::replace(&mut *guard, 0)
    };
    HOOK_TARGET.store(0, Ordering::SeqCst);
    if raw != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(windows::Win32::UI::WindowsAndMessaging::HHOOK(
                raw as *mut std::ffi::c_void,
            ));
        }
    }
}

#[cfg(test)]
#[path = "keyboard_tests.rs"]
mod tests;
