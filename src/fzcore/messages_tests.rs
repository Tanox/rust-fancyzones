//! `messages.rs` 的单测：9 个 `WM_APP` 常量两两互异且落在保留号段内。

use windows::Win32::UI::WindowsAndMessaging::WM_APP;

use super::*;

/// 已登记的全部自定义消息（名字用于断言失败时定位冲突项）。
const ALL: [(u32, &str); 9] = [
    (WM_APP_KB_KEY, "WM_APP_KB_KEY"),
    (WM_APP_DRAG_MOUSE, "WM_APP_DRAG_MOUSE"),
    (WM_APP_NEW_WINDOW, "WM_APP_NEW_WINDOW"),
    (WM_APP_CONFIG_CHANGED, "WM_APP_CONFIG_CHANGED"),
    (WM_APP_KB_UP, "WM_APP_KB_UP"),
    (WM_APP_FIND_MOUSE, "WM_APP_FIND_MOUSE"),
    (WM_APP_EDITOR_PARAMS, "WM_APP_EDITOR_PARAMS"),
    (WM_APP_FIND_MOUSE_CURSOR, "WM_APP_FIND_MOUSE_CURSOR"),
    (WM_APP_WIN_EVENT, "WM_APP_WIN_EVENT"),
];

#[test]
fn registered_messages_are_distinct_and_in_reserved_range() {
    for (i, (value, name)) in ALL.iter().enumerate() {
        assert!(*value > WM_APP, "{name} 未落在 WM_APP 之后");
        assert!(*value <= WM_APP + 15, "{name} 超出保留号段 WM_APP+15");
        for (other, other_name) in ALL.iter().skip(i + 1) {
            assert_ne!(value, other, "{name} 与 {other_name} 冲突");
        }
    }
}

#[test]
fn config_change_does_not_collide_with_hook_messages() {
    assert_ne!(WM_APP_CONFIG_CHANGED, WM_APP_KB_KEY);
    assert_ne!(WM_APP_CONFIG_CHANGED, WM_APP_DRAG_MOUSE);
    assert_ne!(WM_APP_CONFIG_CHANGED, WM_APP_NEW_WINDOW);
}

#[test]
fn editor_params_message_takes_next_free_slot() {
    assert_eq!(WM_APP_EDITOR_PARAMS, WM_APP + 9);
    for (value, name) in ALL.iter().take(6) {
        assert_ne!(WM_APP_EDITOR_PARAMS, *value, "与 {name} 冲突");
    }
}

#[test]
fn find_mouse_cursor_message_takes_next_free_slot() {
    assert_eq!(WM_APP_FIND_MOUSE_CURSOR, WM_APP + 10);
    for (value, name) in ALL.iter().take(7) {
        assert_ne!(WM_APP_FIND_MOUSE_CURSOR, *value, "与 {name} 冲突");
    }
}

#[test]
fn win_event_wakeup_message_takes_next_free_slot() {
    assert_eq!(WM_APP_WIN_EVENT, WM_APP + 11);
    for (value, name) in ALL.iter().take(8) {
        assert_ne!(WM_APP_WIN_EVENT, *value, "与 {name} 冲突");
    }
}
