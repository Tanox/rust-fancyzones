//! 设置键白名单的单测（与 `settings_keys.rs` 分开以控制单文件行数）。

use super::*;

#[test]
fn accepts_known_non_hotkey_keys() {
    assert_eq!(SETTINGS_KEYS.len(), 45);
    assert!(validate_set_key("fancyzones_shiftDrag").is_ok());
    assert!(validate_set_key("fancyzones_highlight_opacity").is_ok());
    assert!(validate_set_key("use_cursorpos_editor_startupscreen").is_ok());
}

#[test]
fn validates_elevated_warnings_toggle() {
    assert!(SETTINGS_KEYS.contains(&ENABLE_WARNINGS_ELEVATED_APPS));
    assert!(BOOL_KEYS.contains(&ENABLE_WARNINGS_ELEVATED_APPS));
    assert!(validate_set_key(ENABLE_WARNINGS_ELEVATED_APPS).is_ok());
    assert!(validate_set_value(ENABLE_WARNINGS_ELEVATED_APPS, "false").is_ok());
    assert!(validate_set_value(ENABLE_WARNINGS_ELEVATED_APPS, "True").is_ok());
    assert!(validate_set_value(ENABLE_WARNINGS_ELEVATED_APPS, "yes").is_err());
}

#[test]
fn validates_find_my_mouse_toggle() {
    // 新键走同一套白名单与布尔校验：`--set find_my_mouse=true/false` 生效，非布尔值被拒
    assert!(SETTINGS_KEYS.contains(&FIND_MY_MOUSE));
    assert!(BOOL_KEYS.contains(&FIND_MY_MOUSE));
    assert!(validate_set_key(FIND_MY_MOUSE).is_ok());
    assert!(validate_set_value(FIND_MY_MOUSE, "true").is_ok());
    assert!(validate_set_value(FIND_MY_MOUSE, "False").is_ok());
    assert!(validate_set_value(FIND_MY_MOUSE, "1").is_err());
    assert!(validate_set_value(FIND_MY_MOUSE, "").is_err());
}

#[test]
fn rejects_unknown_and_hotkey_keys() {
    assert!(validate_set_key("evil_key").is_err());
    assert!(validate_set_key("fancyzones_shiftDrag ").is_err());
    assert!(validate_set_key("fancyzones_editor_hotkey").is_err());
    assert!(validate_set_key("fancyzones_nextTab_hotkey").is_err());
}

#[test]
fn validates_value_types_and_ranges() {
    assert!(validate_set_value("fancyzones_shiftDrag", "True").is_ok());
    assert!(validate_set_value("fancyzones_shiftDrag", "yes").is_err());
    assert!(validate_set_value("fancyzones_highlight_opacity", "50").is_ok());
    assert!(validate_set_value("fancyzones_highlight_opacity", "abc").is_err());
    assert!(validate_set_value("fancyzones_highlight_opacity", "101").is_err());
    assert!(validate_set_value("fancyzones_zoneColor", "#AABBCC").is_ok());
    assert!(validate_set_value("fancyzones_zoneColor", "AABBCC").is_err());
    assert!(validate_set_value("fancyzones_excluded_apps", "foo.exe").is_ok());
}

#[test]
fn hotkey_keys_are_in_key_list() {
    for key in HOTKEY_KEYS {
        assert!(SETTINGS_KEYS.contains(&key), "热键键不在白名单: {key}");
    }
}
