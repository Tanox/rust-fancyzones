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
    // SAFETY: 试注册到 `None`（全局热键，不绑窗口），成功则立刻在同一块里注销；
    // `PROBE_ID` 是本模块私有的试探 id，不与真实热键冲突。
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
    Err(crate::i18n::tf("hotkey_conflict", &[&next.describe()]))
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

        // SAFETY: 测试用全局热键，注册成功即视为「被占用」，用例末尾会注销同一 id。
        let held = unsafe {
            RegisterHotKey(None, 0x7A32, modifiers(&candidate), candidate.code as u32).is_ok()
        };
        if !held {
            // 无交互桌面等环境无法注册热键，跳过占用态断言
            return;
        }

        assert!(!available(&candidate));
        let err = check_change(&Hotkey::default(), &candidate).unwrap_err();
        assert!(err.contains("Ctrl + Alt + Shift + F9"));
        assert!(!err.contains('{'));

        // SAFETY: 注销上面同一个测试 id；无论是否注册成功都调一次，失败被忽略。
        unsafe {
            let _ = UnregisterHotKey(None, 0x7A32);
        }
        assert!(available(&candidate));
    }
}
