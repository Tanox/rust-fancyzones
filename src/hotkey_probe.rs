//! 编辑器热键冲突预检（Windows）：保存前用 RegisterHotKey + UnregisterHotKey
//! 试注册一次，被占用时给出明确提示，而不是等本体注册失败只写日志。

use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
};

use crate::hotkey::Hotkey;

/// 试注册用的临时热键 id（只在当前线程短暂占用，成功后立即注销）。
const PROBE_ID: i32 = 0x7A31;

fn modifiers(hotkey: &Hotkey) -> HOT_KEY_MODIFIERS {
    let mut bits = 0u32;
    if hotkey.alt {
        bits |= MOD_ALT.0;
    }
    if hotkey.ctrl {
        bits |= MOD_CONTROL.0;
    }
    if hotkey.shift {
        bits |= MOD_SHIFT.0;
    }
    if hotkey.win {
        bits |= MOD_WIN.0;
    }
    HOT_KEY_MODIFIERS(bits)
}

/// 试注册并立即注销；返回 false 表示该组合键已被占用或不可注册。
pub fn available(hotkey: &Hotkey) -> bool {
    if hotkey.code == 0 {
        return true;
    }
    unsafe {
        if RegisterHotKey(None, PROBE_ID, modifiers(hotkey), hotkey.code as u32).is_err() {
            return false;
        }
        let _ = UnregisterHotKey(None, PROBE_ID);
    }
    true
}

/// 面板保存前检查：与当前配置相同（本体自己持有该热键）或空热键直接放行，
/// 否则探测占用，返回给用户看的提示文本。
pub fn check_change(current: &Hotkey, next: &Hotkey) -> Result<(), String> {
    if next.code == 0 || next == current {
        return Ok(());
    }
    if available(next) {
        return Ok(());
    }
    Err(format!(
        "编辑器热键 {} 已被系统或其他程序占用，设置未保存。\n请换一个组合键后再保存。",
        next.describe()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hk(win: bool, ctrl: bool, alt: bool, shift: bool, code: i32) -> Hotkey {
        Hotkey {
            win,
            ctrl,
            alt,
            shift,
            code,
        }
    }

    #[test]
    fn modifiers_map_all_flags() {
        let all = modifiers(&hk(true, true, true, true, 0x41));
        assert_eq!(all.0, MOD_WIN.0 | MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0);
        assert_eq!(modifiers(&Hotkey::default()).0, 0);
    }

    #[test]
    fn unchanged_or_empty_hotkey_skips_probe() {
        let current = hk(true, false, false, true, 0xC0);
        assert!(check_change(&current, &current).is_ok());
        assert!(check_change(&current, &Hotkey::default()).is_ok());
    }

    #[test]
    fn occupied_hotkey_is_reported() {
        let candidate = hk(false, true, true, true, 0x78); // Ctrl+Alt+Shift+F9
        let held = unsafe {
            RegisterHotKey(None, 0x7A32, modifiers(&candidate), candidate.code as u32).is_ok()
        };
        if !held {
            // 无交互桌面等环境无法注册热键，跳过占用态断言
            return;
        }

        assert!(!available(&candidate));
        let err = check_change(&Hotkey::default(), &candidate).unwrap_err();
        assert!(err.contains("已被系统或其他程序占用"));
        assert!(err.contains("Ctrl + Alt + Shift + F9"));

        unsafe {
            let _ = UnregisterHotKey(None, 0x7A32);
        }
        assert!(available(&candidate));
    }
}
