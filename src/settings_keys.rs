//! 配置键白名单：`--set` 命令行只允许写入已知的 fancyzones 设置项。

/// 提权窗口警告气泡开关（对齐上游 `enable_warnings_elevated_apps`，默认 true）。
pub(crate) const ENABLE_WARNINGS_ELEVATED_APPS: &str = "enable_warnings_elevated_apps";
/// 寻找鼠标指针开关（本仓库新增键 `find_my_mouse`，默认 true：晃动鼠标时放大指针）。
pub(crate) const FIND_MY_MOUSE: &str = "find_my_mouse";
/// fancyzones 设置键全集（与 `settings.json` 的 `properties` 键一致，共 45 项）。
#[rustfmt::skip]
pub(crate) const SETTINGS_KEYS: [&str; 45] = [
    ENABLE_WARNINGS_ELEVATED_APPS,
    "fancyzones_allowChildWindowSnap",
    "fancyzones_allowPopupWindowSnap",
    "fancyzones_appLastZone_moveWindows",
    "fancyzones_disableRoundCornersOnSnap",
    "fancyzones_displayOrWorkAreaChange_moveWindows",
    "fancyzones_editor_hotkey",
    "fancyzones_excluded_apps",
    "fancyzones_flashZonesOnQuickSwitch",
    "fancyzones_highlight_opacity",
    "fancyzones_layoutNameLabelBackgroundColor",
    "fancyzones_layoutNameLabelDuration",
    "fancyzones_layoutNameLabelEnabled",
    "fancyzones_layoutNameLabelFontSize",
    "fancyzones_layoutNameLabelPadding",
    "fancyzones_layoutNameLabelPlacement",
    "fancyzones_layoutNameLabelTextColor",
    "fancyzones_makeDraggedWindowTransparent",
    "fancyzones_monitorRotation",
    "fancyzones_monitorRotation_hotkey",
    "fancyzones_mouseMiddleClickSpanningMultipleZones",
    "fancyzones_mouseSwitch",
    "fancyzones_mouseWheelLayoutSwitch",
    "fancyzones_moveWindowAcrossMonitors",
    "fancyzones_moveWindowsBasedOnPosition",
    "fancyzones_nextTab_hotkey",
    "fancyzones_openWindowOnActiveMonitor",
    "fancyzones_overlappingZonesAlgorithm",
    "fancyzones_overrideSnapHotkeys",
    "fancyzones_prevTab_hotkey",
    "fancyzones_quickLayoutSwitch",
    "fancyzones_restoreSize",
    "fancyzones_shiftDrag",
    "fancyzones_showZoneNumber",
    "fancyzones_show_on_all_monitors",
    "fancyzones_span_zones_across_monitors",
    "fancyzones_systemTheme",
    "fancyzones_windowSwitching",
    "fancyzones_zoneBorderColor",
    "fancyzones_zoneColor",
    "fancyzones_zoneHighlightColor",
    "fancyzones_zoneNumberColor",
    "fancyzones_zoneSetChange_moveWindows",
    FIND_MY_MOUSE,
    "use_cursorpos_editor_startupscreen",
];

/// 值为热键对象（JSON 对象）的键，不能用 `--set` 的字符串/数字语义写入。
pub(crate) const HOTKEY_KEYS: [&str; 4] = [
    "fancyzones_editor_hotkey",
    "fancyzones_nextTab_hotkey",
    "fancyzones_prevTab_hotkey",
    "fancyzones_monitorRotation_hotkey",
];

/// 布尔设置键（`--set` 只接受 true/false）。
const BOOL_KEYS: [&str; 28] = [
    ENABLE_WARNINGS_ELEVATED_APPS,
    "fancyzones_allowChildWindowSnap",
    "fancyzones_allowPopupWindowSnap",
    "fancyzones_appLastZone_moveWindows",
    "fancyzones_disableRoundCornersOnSnap",
    "fancyzones_displayOrWorkAreaChange_moveWindows",
    "fancyzones_flashZonesOnQuickSwitch",
    "fancyzones_layoutNameLabelEnabled",
    "fancyzones_makeDraggedWindowTransparent",
    "fancyzones_monitorRotation",
    "fancyzones_mouseMiddleClickSpanningMultipleZones",
    "fancyzones_mouseSwitch",
    "fancyzones_mouseWheelLayoutSwitch",
    "fancyzones_moveWindowAcrossMonitors",
    "fancyzones_moveWindowsBasedOnPosition",
    "fancyzones_openWindowOnActiveMonitor",
    "fancyzones_overrideSnapHotkeys",
    "fancyzones_quickLayoutSwitch",
    "fancyzones_restoreSize",
    "fancyzones_shiftDrag",
    "fancyzones_showZoneNumber",
    "fancyzones_show_on_all_monitors",
    "fancyzones_span_zones_across_monitors",
    "fancyzones_systemTheme",
    "fancyzones_windowSwitching",
    "fancyzones_zoneSetChange_moveWindows",
    FIND_MY_MOUSE,
    "use_cursorpos_editor_startupscreen",
];

/// 整数设置键及允许范围（与面板控件范围一致）。
const INT_KEYS: [(&str, i32, i32); 6] = [
    ("fancyzones_highlight_opacity", 0, 100),
    ("fancyzones_layoutNameLabelDuration", 300, 10000),
    ("fancyzones_layoutNameLabelFontSize", 8, 128),
    ("fancyzones_layoutNameLabelPadding", 0, 64),
    ("fancyzones_layoutNameLabelPlacement", 0, 6),
    ("fancyzones_overlappingZonesAlgorithm", 0, 3),
];

/// 颜色设置键（`#RRGGBB`）。
const COLOR_KEYS: [&str; 6] = [
    "fancyzones_layoutNameLabelBackgroundColor",
    "fancyzones_layoutNameLabelTextColor",
    "fancyzones_zoneBorderColor",
    "fancyzones_zoneColor",
    "fancyzones_zoneHighlightColor",
    "fancyzones_zoneNumberColor",
];

/// 校验 `--set key=value` 的键：未知键或热键对象键返回可读错误。
pub(crate) fn validate_set_key(key: &str) -> Result<(), String> {
    if !SETTINGS_KEYS.contains(&key) {
        return Err(format!("忽略未知设置项: {key}"));
    }
    if HOTKEY_KEYS.contains(&key) {
        return Err(format!("热键设置项请使用 --sethotkey: {key}"));
    }
    Ok(())
}

/// 校验 `--set` 的值类型与范围（布尔/整数/颜色/字符串），不合法时拒绝写入以免写坏配置。
pub(crate) fn validate_set_value(key: &str, raw: &str) -> Result<(), String> {
    if BOOL_KEYS.contains(&key) {
        if matches!(raw.trim().to_ascii_lowercase().as_str(), "true" | "false") {
            return Ok(());
        }
        return Err(format!("设置项 {key} 需要布尔值 true/false，已忽略: {raw}"));
    }
    if let Some(&(_, min, max)) = INT_KEYS.iter().find(|(name, _, _)| *name == key) {
        return match raw.trim().parse::<i32>() {
            Ok(n) if (min..=max).contains(&n) => Ok(()),
            Ok(n) => Err(format!("设置项 {key} 需在 {min}–{max} 之间，已忽略: {n}")),
            Err(_) => Err(format!("设置项 {key} 需要整数，已忽略: {raw}")),
        };
    }
    if COLOR_KEYS.contains(&key) {
        let text = raw.trim();
        let hex_ok = text.len() == 7
            && text.starts_with('#')
            && text[1..].bytes().all(|b| b.is_ascii_hexdigit());
        if hex_ok {
            return Ok(());
        }
        return Err(format!("设置项 {key} 需要 #RRGGBB 颜色，已忽略: {raw}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_non_hotkey_keys() {
        assert_eq!(SETTINGS_KEYS.len(), 44);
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
}
