//! 全局低层键盘钩子（`WH_KEYBOARD_LL`）：编辑器热键、布局热键、
//! 同分区窗口切换热键与 `Win+方向键` 键盘吸附。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, SetWindowsHookExW, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::hotkey::Hotkey;

use super::{commands, drag, editor, state};

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

fn matches(hk: &Hotkey, vk: u32, win: bool, ctrl: bool, alt: bool, shift: bool) -> bool {
    hk.code != 0
        && hk.code as u32 == vk
        && hk.win == win
        && hk.ctrl == ctrl
        && hk.alt == alt
        && hk.shift == shift
}

/// 按键处理：返回 `true` 表示吞掉该按键（不再传给系统）。
fn on_key_down(vk: u32) -> bool {
    let win = key_down(0x5B) || key_down(0x5C);
    let ctrl = key_down(0x11);
    let alt = key_down(0x12);
    let shift = key_down(0x10);
    let (settings, hotkeys) = state::with(|s| (s.settings.clone(), s.layout_hotkeys.clone()));

    if matches(&settings.editor_hotkey, vk, win, ctrl, alt, shift) {
        editor::toggle();
        return false;
    }
    if settings.window_switching && !drag::is_active() {
        if matches(&settings.next_tab_hotkey, vk, win, ctrl, alt, shift) {
            return commands::cycle_windows(false);
        }
        if matches(&settings.prev_tab_hotkey, vk, win, ctrl, alt, shift) {
            return commands::cycle_windows(true);
        }
    }
    if settings.quick_layout_switch && win && ctrl && alt && (0x30..=0x39).contains(&vk) {
        let digit = (vk - 0x30) as i32;
        if let Some((_, uuid)) = hotkeys.iter().find(|(key, _)| *key == digit) {
            return commands::apply_layout_hotkey(uuid);
        }
    }
    if settings.override_snap_hotkeys && !drag::is_active() {
        let chord = win && ((!shift && !ctrl) || (ctrl && alt));
        let arrow = matches!(vk, 0x25..=0x28);
        let allowed = vk == 0x25 || vk == 0x27 || settings.move_windows_based_on_position;
        if chord
            && arrow
            && allowed
            && commands::snap_by_keyboard(vk, settings.move_window_across_monitors)
        {
            return true;
        }
    }
    false
}

unsafe extern "system" fn kb_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && (wparam.0 == WM_KEYDOWN as usize || wparam.0 == WM_SYSKEYDOWN as usize) {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        if on_key_down(info.vkCode) {
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// 安装全局键盘钩子；需在消息循环所在线程调用。
pub fn install() -> bool {
    unsafe {
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        match SetWindowsHookExW(WH_KEYBOARD_LL, Some(kb_proc), Some(HINSTANCE(module.0)), 0) {
            Ok(hook) => {
                *HOOK.lock().unwrap_or_else(|e| e.into_inner()) = hook.0 as isize;
                true
            }
            Err(_) => false,
        }
    }
}

/// 存原始指针值（`HHOOK` 非 `Send`，静态量只存 `isize`）
static HOOK: std::sync::Mutex<isize> = std::sync::Mutex::new(0);

pub fn uninstall() {
    let raw = {
        let mut guard = HOOK.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::replace(&mut *guard, 0)
    };
    if raw != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(windows::Win32::UI::WindowsAndMessaging::HHOOK(
                raw as *mut std::ffi::c_void,
            ));
        }
    }
}
