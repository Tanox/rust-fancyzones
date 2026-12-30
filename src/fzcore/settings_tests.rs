use super::*;
use crate::hotkey::Hotkey;
use crate::store::Store;
use serde_json::json;

fn store_with(entries: &[(&str, serde_json::Value)]) -> Store {
    let mut props = serde_json::Map::new();
    for (key, value) in entries {
        props.insert((*key).into(), json!({ "value": value }));
    }
    let root = json!({ "name": "FancyZones", "version": "1.0", "properties": props });
    Store::from_text(&root.to_string()).unwrap()
}

#[test]
fn defaults_when_keys_missing() {
    let store = store_with(&[]);
    let s = Settings::from_store(&store);
    assert!(s.shift_drag);
    assert!(s.show_zone_number);
    assert_eq!(s.highlight_opacity, 50);
    assert_eq!(s.zone_color, (170, 205, 255));
    assert_eq!(s.editor_hotkey.code, 0xC0);
    assert!(s.editor_hotkey.win && s.editor_hotkey.shift);
    // 上游默认值：鼠标三项关闭、系统主题开启、弹出窗口不放行、旋转模式关闭（默认 Alt+X）
    assert!(!s.mouse_switch);
    assert!(!s.mouse_middle_click_spanning_multiple_zones);
    assert!(!s.mouse_wheel_layout_switch);
    assert!(s.system_theme);
    assert!(!s.allow_popup_window_snap);
    assert!(!s.monitor_rotation);
    assert_eq!(s.monitor_rotation_hotkey.code, 0x58);
    assert!(s.monitor_rotation_hotkey.alt);
    assert!(!s.monitor_rotation_hotkey.win && !s.monitor_rotation_hotkey.ctrl);
}

#[test]
fn reads_values_and_ignores_out_of_range_ints() {
    let store = store_with(&[
        ("fancyzones_shiftDrag", json!(false)),
        ("fancyzones_overrideSnapHotkeys", json!(true)),
        ("fancyzones_highlight_opacity", json!(150)),
        ("fancyzones_overlappingZonesAlgorithm", json!(9)),
        ("fancyzones_zoneColor", json!("#F5FCFF")),
        ("fancyzones_zoneBorderColor", json!("bad")),
        (
            "fancyzones_editor_hotkey",
            json!({"win": true, "ctrl": true, "alt": false, "shift": false, "code": 192}),
        ),
    ]);
    let s = Settings::from_store(&store);
    assert!(!s.shift_drag);
    assert!(s.override_snap_hotkeys);
    // 越界忽略（对齐上游 Settings.cpp）：不夹取成边界值，保留默认（opacity 50、algorithm 0）
    assert_eq!(s.highlight_opacity, 50);
    assert_eq!(s.overlapping_algorithm, 0);
    assert_eq!(s.zone_color, (245, 252, 255));
    assert_eq!(s.zone_border_color, (255, 255, 255));
    let hk = Hotkey {
        win: true,
        ctrl: true,
        alt: false,
        shift: false,
        code: 192,
    };
    assert_eq!(s.editor_hotkey, hk);
}

#[test]
fn reads_mouse_theme_popup_and_rotation_keys() {
    let store = store_with(&[
        ("fancyzones_mouseSwitch", json!(true)),
        (
            "fancyzones_mouseMiddleClickSpanningMultipleZones",
            json!(true),
        ),
        ("fancyzones_mouseWheelLayoutSwitch", json!(true)),
        ("fancyzones_systemTheme", json!(false)),
        ("fancyzones_allowPopupWindowSnap", json!(true)),
        ("fancyzones_monitorRotation", json!(true)),
        (
            "fancyzones_monitorRotation_hotkey",
            json!({"win": true, "ctrl": false, "alt": true, "shift": false, "code": 0x58}),
        ),
    ]);
    let s = Settings::from_store(&store);
    assert!(s.mouse_switch);
    assert!(s.mouse_middle_click_spanning_multiple_zones);
    assert!(s.mouse_wheel_layout_switch);
    assert!(!s.system_theme);
    assert!(s.allow_popup_window_snap);
    assert!(s.monitor_rotation);
    assert!(s.monitor_rotation_hotkey.win && s.monitor_rotation_hotkey.alt);
    assert_eq!(s.monitor_rotation_hotkey.code, 0x58);
}

#[test]
fn excluded_apps_split_and_match() {
    let store = store_with(&[(
        "fancyzones_excluded_apps",
        json!("TaskMgr.exe\rwechatapp.exe\r"),
    )]);
    let s = Settings::from_store(&store);
    assert_eq!(s.excluded_apps.len(), 2);
    assert!(s.is_excluded("taskmgr.exe"));
    assert!(s.is_excluded("TASKMGR"));
    assert!(s.is_excluded("WeChatApp.EXE"));
    assert!(!s.is_excluded("notepad.exe"));
}

#[test]
fn parse_color_handles_formats() {
    assert_eq!(parse_color("#112233", (0, 0, 0)), (0x11, 0x22, 0x33));
    assert_eq!(parse_color("aabbcc", (0, 0, 0)), (0xaa, 0xbb, 0xcc));
    assert_eq!(parse_color("#12", (1, 2, 3)), (1, 2, 3));
}

#[test]
fn try_load_rejects_corrupt_settings() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("fz-settings-test-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("settings.json");
    std::fs::write(
        &file,
        r#"{"properties":{"fancyzones_shiftDrag":{"value":false}}}"#,
    )
    .unwrap();
    let loaded = Settings::try_load_from(&file).expect("valid settings should load");
    assert!(!loaded.shift_drag);
    // 主文件截断且无可用备份：热加载必须拒收，而不是把默认设置套进来
    std::fs::write(&file, r#"{"properties":{"fancyzones_sh"#).unwrap();
    assert!(Settings::try_load_from(&file).is_none());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn reads_layout_name_label_style_keys() {
    let store = store_with(&[
        ("fancyzones_layoutNameLabelEnabled", json!(false)),
        ("fancyzones_layoutNameLabelPlacement", json!(12)),
        ("fancyzones_layoutNameLabelTextColor", json!("#112233")),
        (
            "fancyzones_layoutNameLabelBackgroundColor",
            json!("#445566"),
        ),
        ("fancyzones_layoutNameLabelFontSize", json!(500)),
        ("fancyzones_layoutNameLabelPadding", json!(-4)),
        ("fancyzones_layoutNameLabelDuration", json!(50)),
    ]);
    let s = Settings::from_store(&store);
    assert!(!s.layout_name_label_enabled);
    // 越界 placement 忽略取默认 1（顶部居中），不夹取成 6
    assert_eq!(s.layout_name_label_placement, 1);
    assert_eq!(s.layout_name_label_text_color, (0x11, 0x22, 0x33));
    assert_eq!(s.layout_name_label_background_color, (0x44, 0x55, 0x66));
    assert_eq!(s.layout_name_label_font_size, 128);
    assert_eq!(s.layout_name_label_padding, 0);
    assert_eq!(s.layout_name_label_duration, 300);
}

#[test]
fn out_of_range_values_fall_back_to_default() {
    let r = super::settings_load::in_range_or;
    assert_eq!(r(101, 0, 100, 50), 50);
    assert_eq!(r(-1, 0, 6, 1), 1);
    assert_eq!(r(3, 0, 6, 1), 3);
    assert_eq!(r(0, 0, 3, 0), 0);
    assert_eq!(r(100, 0, 100, 50), 100);
}

#[test]
fn find_my_mouse_defaults_on_and_reads_config() {
    // 默认开启（缺键时 true）
    let s = Settings::from_store(&store_with(&[]));
    assert!(s.find_my_mouse);
    // 显式关闭后读回 false，重新开启读回 true
    let off = store_with(&[("find_my_mouse", json!(false))]);
    assert!(!Settings::from_store(&off).find_my_mouse);
    let on = store_with(&[("find_my_mouse", json!(true))]);
    assert!(Settings::from_store(&on).find_my_mouse);
    // 默认值本身也必须是 true（面板开关与 i18n 的默认态以此为准）
    assert!(Settings::default().find_my_mouse);
}
