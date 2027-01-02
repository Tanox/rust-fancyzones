use super::*;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
};

#[cfg(windows)]
const PROBE_HOLD_ID: i32 = 0x7A33;

#[cfg(windows)]
fn store_with_current(code: i32) -> Store {
    let text = format!(
        r#"{{"properties":{{"fancyzones_editor_hotkey":{{"value":{{"win":true,"ctrl":false,"alt":false,"shift":true,"code":{code},"key":""}}}}}}}}"#
    );
    Store::from_text(&text).unwrap()
}

#[cfg(windows)]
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
fn parses_settings_key_aliases() {
    assert_eq!(resolve_key("editor"), Some("fancyzones_editor_hotkey"));
    assert_eq!(resolve_key("NEXTTAB"), Some("fancyzones_nextTab_hotkey"));
    assert_eq!(resolve_key("prev_tab"), None);
    assert_eq!(resolve_key("prevTab"), Some("fancyzones_prevTab_hotkey"));
    assert_eq!(
        resolve_key("monitorRotation"),
        Some("fancyzones_monitorRotation_hotkey")
    );
    // 无热键名：默认编辑器热键（兼容旧用法）
    assert_eq!(
        parse_tokens(&["win+shift+`".to_string()]),
        Some((
            "fancyzones_editor_hotkey".to_string(),
            "win+shift+`".to_string()
        ))
    );
    // 键名=组合 与 键名 组合 两种写法
    assert_eq!(
        parse_tokens(&["nextTab=win+ctrl+k".to_string()]),
        Some((
            "fancyzones_nextTab_hotkey".to_string(),
            "win+ctrl+k".to_string()
        ))
    );
    assert_eq!(
        parse_tokens(&["nextTab".to_string(), "win+ctrl+k".to_string()]),
        Some((
            "fancyzones_nextTab_hotkey".to_string(),
            "win+ctrl+k".to_string()
        ))
    );
    assert_eq!(parse_tokens(&[]), None);
    assert_eq!(
        parse_tokens(&["bogus".to_string(), "win+k".to_string()]),
        None
    );
}

#[cfg(windows)]
#[test]
fn same_as_current_passes() {
    let store = store_with_current(0xC0);
    let key = "fancyzones_editor_hotkey";
    let current = store.get_hotkey(key);
    // 与当前配置相同：即使本体正持有该键也放行
    assert!(check_hotkey(&store, key, &current).is_ok());
}

#[cfg(windows)]
#[test]
fn occupied_combo_is_rejected() {
    let cand = candidate(0x78);
    let mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0);
    // SAFETY: 无指针入参；用固定 id 注册到当前线程消息队列，失败说明环境不支持，直接跳过断言。
    let held = unsafe { RegisterHotKey(None, PROBE_HOLD_ID, mods, cand.code as u32).is_ok() };
    if !held {
        // 无交互桌面等环境无法注册热键，跳过占用态断言
        return;
    }
    let store = store_with_current(0xC0);
    let err = check_hotkey(&store, "fancyzones_editor_hotkey", &cand).unwrap_err();
    assert!(err.contains("F9"));
    assert!(!err.contains('{'));
    // SAFETY: 与上面的 `RegisterHotKey` 同 id、同线程配对注销；未注册成功时返回失败并被忽略。
    unsafe {
        let _ = UnregisterHotKey(None, PROBE_HOLD_ID);
    }
}

#[cfg(windows)]
#[test]
fn duplicate_with_other_configured_hotkey_is_rejected() {
    // 当前 nextTab 热键为 Win+Ctrl+K；把它原样设为 prevTab 应被拒绝
    let text = r#"{"properties":{"fancyzones_nextTab_hotkey":{"value":{"win":true,"ctrl":true,"alt":false,"shift":false,"code":75,"key":""}}}}"#;
    let store = Store::from_text(text).unwrap();
    let dup = store.get_hotkey("fancyzones_nextTab_hotkey");
    let err = check_hotkey(&store, "fancyzones_prevTab_hotkey", &dup).unwrap_err();
    assert!(err.contains("fancyzones_nextTab_hotkey"));
}
