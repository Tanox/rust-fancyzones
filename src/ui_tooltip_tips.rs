//! 设置键 → tooltip 词条键的对照表（与 `Form::toggles` 一一对应）。
//! 单独成文件：纯数据与查表，跟着 `ui_tooltip.rs` 一起被 G1 单文件 200 行限制。
/// 设置键 → tooltip 词条键（与 `Form::toggles` 一一对应）。
pub(crate) const TIPS: [(&str, &str); 29] = [
    ("fancyzones_shiftDrag", "tip_shift_drag"),
    ("fancyzones_mouseSwitch", "tip_mouse_switch"),
    (
        "fancyzones_mouseMiddleClickSpanningMultipleZones",
        "tip_mouse_middle_click",
    ),
    (
        "fancyzones_overrideSnapHotkeys",
        "tip_override_snap_hotkeys",
    ),
    (
        "fancyzones_makeDraggedWindowTransparent",
        "tip_drag_transparent",
    ),
    ("fancyzones_allowChildWindowSnap", "tip_child_window_snap"),
    ("fancyzones_allowPopupWindowSnap", "tip_popup_window_snap"),
    (
        "fancyzones_disableRoundCornersOnSnap",
        "tip_disable_round_corners",
    ),
    ("fancyzones_zoneSetChange_moveWindows", "tip_zone_set_move"),
    (
        "fancyzones_displayOrWorkAreaChange_moveWindows",
        "tip_display_change_move",
    ),
    ("fancyzones_appLastZone_moveWindows", "tip_app_last_zone"),
    (
        "fancyzones_openWindowOnActiveMonitor",
        "tip_open_on_active_monitor",
    ),
    ("fancyzones_restoreSize", "tip_restore_size"),
    (
        "fancyzones_moveWindowAcrossMonitors",
        "tip_move_across_monitors",
    ),
    ("fancyzones_span_zones_across_monitors", "tip_span_zones"),
    ("fancyzones_show_on_all_monitors", "tip_show_all_monitors"),
    ("fancyzones_quickLayoutSwitch", "tip_quick_layout_switch"),
    ("fancyzones_flashZonesOnQuickSwitch", "tip_flash_zones"),
    (
        "fancyzones_mouseWheelLayoutSwitch",
        "tip_wheel_layout_switch",
    ),
    ("fancyzones_windowSwitching", "tip_window_switching"),
    ("fancyzones_showZoneNumber", "tip_show_zone_number"),
    ("fancyzones_systemTheme", "tip_system_theme"),
    (
        "fancyzones_moveWindowsBasedOnPosition",
        "tip_move_based_on_position",
    ),
    ("fancyzones_monitorRotation", "tip_monitor_rotation"),
    ("use_cursorpos_editor_startupscreen", "tip_cursorpos_editor"),
    ("fancyzones_layoutNameLabelEnabled", "tip_layout_name_label"),
    ("enable_warnings_elevated_apps", "tip_elevated_warnings"),
    ("find_my_mouse", "tip_find_my_mouse"),
    ("find_my_mouse_glow", "tip_find_my_mouse_glow"),
];

pub(crate) fn tip_key(id: &str) -> Option<&'static str> {
    TIPS.iter().find(|(key, _)| *key == id).map(|(_, tip)| *tip)
}
