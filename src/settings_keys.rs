//! 配置键白名单：`--set` 命令行只允许写入已知的 FancyZones 设置项。

/// FancyZones 设置键全集（与 `settings.json` 的 `properties` 键一致，共 43 项）。
#[rustfmt::skip]
pub(crate) const SETTINGS_KEYS: [&str; 43] = [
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
    "use_cursorpos_editor_startupscreen",
];

/// 值为热键对象（JSON 对象）的键，不能用 `--set` 的字符串/数字语义写入。
const HOTKEY_KEYS: [&str; 4] = [
    "fancyzones_editor_hotkey",
    "fancyzones_nextTab_hotkey",
    "fancyzones_prevTab_hotkey",
    "fancyzones_monitorRotation_hotkey",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_non_hotkey_keys() {
        assert_eq!(SETTINGS_KEYS.len(), 43);
        assert!(validate_set_key("fancyzones_shiftDrag").is_ok());
        assert!(validate_set_key("fancyzones_highlight_opacity").is_ok());
        assert!(validate_set_key("use_cursorpos_editor_startupscreen").is_ok());
    }

    #[test]
    fn rejects_unknown_and_hotkey_keys() {
        assert!(validate_set_key("evil_key").is_err());
        assert!(validate_set_key("fancyzones_shiftDrag ").is_err());
        assert!(validate_set_key("fancyzones_editor_hotkey").is_err());
        assert!(validate_set_key("fancyzones_nextTab_hotkey").is_err());
    }

    #[test]
    fn hotkey_keys_are_in_key_list() {
        for key in HOTKEY_KEYS {
            assert!(SETTINGS_KEYS.contains(&key), "热键键不在白名单: {key}");
        }
    }
}
