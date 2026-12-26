use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
};

const PROBE_HOLD_ID: i32 = 0x7A33;

fn store_with_current(code: i32) -> Store {
    let text = format!(
        r#"{{"properties":{{"fancyzones_editor_hotkey":{{"value":{{"win":true,"ctrl":false,"alt":false,"shift":true,"code":{code},"key":""}}}}}}}}"#
    );
    Store::from_text(&text).unwrap()
}

fn candidate(code: i32) -> Hotkey {
    Hotkey {
        win: false,
        ctrl: true,
        alt: true,
        shift: true,
        code,
    }
}

#[test]
fn same_as_current_passes() {
    let store = store_with_current(0xC0);
    let current = store.get_hotkey("fancyzones_editor_hotkey");
    // 与当前配置相同：即使本体正持有该键也放行
    assert!(check_editor_hotkey(&store, &current).is_ok());
}

#[test]
fn occupied_combo_is_rejected() {
    let cand = candidate(0x78);
    let mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0);
    let held = unsafe { RegisterHotKey(None, PROBE_HOLD_ID, mods, cand.code as u32).is_ok() };
    if !held {
        // 无交互桌面等环境无法注册热键，跳过占用态断言
        return;
    }
    let store = store_with_current(0xC0);
    let err = check_editor_hotkey(&store, &cand).unwrap_err();
    assert!(err.contains("F9"));
    assert!(!err.contains('{'));
    unsafe {
        let _ = UnregisterHotKey(None, PROBE_HOLD_ID);
    }
}
