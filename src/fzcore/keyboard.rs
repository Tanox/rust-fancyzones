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
#[path = "keyboard_state.rs"]
mod keyboard_state;
pub(super) use keyboard_match::rotation_chord_down;
use keyboard_match::{
    classify, foreground_ready, is_quick_layout, is_snap_chord, matches, quick_digit,
};

/// 主消息窗口异步处理按键的消息号（`wParam` = 虚拟键码，`lParam` = 修饰键位掩码）。
pub(super) const WM_APP_KB_KEY: u32 = WM_APP + 3;
/// 按键释放消息（仅在旋转预览激活时投递；`wParam` = 虚拟键码，`lParam` = 释放后的修饰键位掩码）。
pub(super) const WM_APP_KB_UP: u32 = WM_APP + 7;

/// 当前旋转和弦是否成立（用钩子跟踪的按键按下状态）。
pub(super) fn rotation_chord_active(settings: &crate::fzcore::settings::Settings) -> bool {
    rotation_chord_down(settings, keyboard_state::modifiers())
}

const MOD_WIN: u32 = 1;
const MOD_CTRL: u32 = 2;
const MOD_ALT: u32 = 4;
const MOD_SHIFT: u32 = 8;

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

/// 安装钩子时用异步键盘状态初始化已按下的修饰键（后续事件由钩子自行跟踪）。
fn seed_modifiers() {
    keyboard_state::reset();
    for vk in [
        0x5B, 0x5C, 0x11, 0xA2, 0xA3, 0x12, 0xA4, 0xA5, 0x10, 0xA0, 0xA1,
    ] {
        if key_down(vk) {
            keyboard_state::press(vk as u32);
        }
    }
}

/// 主消息循环里执行具体热键动作（此上下文可安全读盘与操作窗口）。
pub(super) fn on_key_message(vk: u32, mods: u32) {
    let snap = state::hook_snapshot();
    let settings = &snap.settings;
    let hotkeys = &snap.layout_hotkeys;
    // 旋转模式：按住 monitorRotation_hotkey 和弦期间左右方向键排定轮转（760ms 延迟提交）并显示分区预览
    if settings.monitor_rotation {
        let hk = &settings.monitor_rotation_hotkey;
        if (vk == 0x25 || vk == 0x27) && rotation_chord_down(settings, mods) {
            super::rotation_preview::request_rotate(settings, vk == 0x25);
            return;
        }
        if matches(hk, vk, mods) {
            super::rotation_preview::show(settings);
            return;
        }
    }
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
    if settings.quick_layout_switch && is_quick_layout(vk, mods, drag::is_active()) {
        if let Some(digit) = quick_digit(vk) {
            if let Some((_, uuid)) = hotkeys.iter().find(|(key, _)| *key == digit) {
                let _ = commands::apply_layout_hotkey(uuid);
                return;
            }
        }
    }
    if settings.override_snap_hotkeys
        && !drag::is_active()
        && is_snap_chord(vk, mods, settings.move_windows_based_on_position)
    {
        let _ = commands::snap_by_keyboard(vk, mods & MOD_ALT != 0);
    }
}

unsafe extern "system" fn kb_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let vk = info.vkCode;
        let down = wparam.0 == WM_KEYDOWN as usize || wparam.0 == WM_SYSKEYDOWN as usize;
        let up = wparam.0 == WKEYUP as usize || wparam.0 == WMSYSKEYUP as usize;
        // 拖拽期间按下/松开 Shift：立即请求主线程重算吸附状态（不必等鼠标移动）
        if (down || up) && matches!(vk, 0x10 | 0xA0 | 0xA1) && drag::is_active() {
            drag::notify_modifier_change();
        }
        if down {
            let repeat = keyboard_state::press(vk);
            let target = HOOK_TARGET.load(Ordering::SeqCst);
            if target != 0 {
                let mods = keyboard_state::modifiers();
                if let Some(swallow) = classify(vk, mods, foreground_ready) {
                    // 自动重复只维持吞键语义，不重复投递热键动作
                    if !repeat {
                        let _ = PostMessageW(
                            Some(HWND(target as *mut std::ffi::c_void)),
                            WM_APP_KB_KEY,
                            WPARAM(vk as usize),
                            LPARAM(mods as isize),
                        );
                    }
                    if swallow {
                        return LRESULT(1);
                    }
                }
            }
        } else if up {
            keyboard_state::release(vk);
            let target = HOOK_TARGET.load(Ordering::SeqCst);
            if target != 0 && super::rotation_preview::is_active() {
                let _ = PostMessageW(
                    Some(HWND(target as *mut std::ffi::c_void)),
                    WM_APP_KB_UP,
                    WPARAM(vk as usize),
                    LPARAM(keyboard_state::modifiers() as isize),
                );
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

const WKEYUP: u32 = 0x0101;
const WMSYSKEYUP: u32 = 0x0105;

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
                seed_modifiers();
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
