//! 从 `settings.json` 解析本体设置（热键、颜色、排除列表）。

use super::{parse_color, Settings};
use crate::hotkey::Hotkey;
use crate::store::Store;

fn color_of(store: &Store, key: &str, fallback: (u8, u8, u8)) -> (u8, u8, u8) {
    parse_color(&store.get_string(key, ""), fallback)
}

/// 读热键；配置里没有该键（或 code 为 0）时回落默认热键。
fn hotkey_or(store: &Store, key: &str, fallback: Hotkey) -> Hotkey {
    let hk = store.get_hotkey(key);
    if hk.code == 0 {
        fallback
    } else {
        hk
    }
}

/// 越界忽略语义（对齐上游 placement / algorithm 的校验）：值落在 `[min, max]` 内才采纳，否则取默认值。
pub(super) fn in_range_or(value: i32, min: i32, max: i32, fallback: i32) -> i32 {
    let inside = (min..=max).contains(&value).then_some(value);
    inside.unwrap_or(fallback)
}

impl Settings {
    pub fn load() -> Self {
        Self::from_store(&Store::load())
    }

    /// 热加载用：配置主文件与备份都读不出来时返回 `None`，保留现有设置不被默认值覆盖。
    pub fn try_load() -> Option<Self> {
        Self::try_load_from(&crate::store::settings_file())
    }

    pub(crate) fn try_load_from(file: &std::path::Path) -> Option<Self> {
        let store = Store::load_from(file);
        if store.load_error().is_some() {
            return None;
        }
        Some(Self::from_store(&store))
    }

    pub fn from_store(s: &Store) -> Self {
        let d = Self::default();
        let excluded = s.get_string("fancyzones_excluded_apps", "");
        let excluded_apps = excluded
            .split(['\r', '\n'])
            .map(|line| line.trim().to_ascii_lowercase())
            .filter(|line| !line.is_empty())
            .collect();
        let b = |key: &str, fallback: bool| s.get_bool(key, fallback);
        // 寻找鼠标的数值项：越界忽略（与 algorithm / opacity 一致），避免手改配置写出离谱倍率
        let fz = |key: &str, fallback: i32, min: i32, max: i32| {
            in_range_or(s.get_int(key, fallback), min, max, fallback)
        };
        let mut cfg = Self {
            shift_drag: b("fancyzones_shiftDrag", d.shift_drag),
            mouse_switch: b("fancyzones_mouseSwitch", d.mouse_switch),
            mouse_middle_click_spanning_multiple_zones: b(
                "fancyzones_mouseMiddleClickSpanningMultipleZones",
                d.mouse_middle_click_spanning_multiple_zones,
            ),
            mouse_wheel_layout_switch: b(
                "fancyzones_mouseWheelLayoutSwitch",
                d.mouse_wheel_layout_switch,
            ),
            override_snap_hotkeys: b("fancyzones_overrideSnapHotkeys", d.override_snap_hotkeys),
            move_window_across_monitors: b(
                "fancyzones_moveWindowAcrossMonitors",
                d.move_window_across_monitors,
            ),
            move_windows_based_on_position: b(
                "fancyzones_moveWindowsBasedOnPosition",
                d.move_windows_based_on_position,
            ),
            overlapping_algorithm: s.get_int(
                "fancyzones_overlappingZonesAlgorithm",
                d.overlapping_algorithm,
            ),
            display_or_work_area_change_move_windows: b(
                "fancyzones_displayOrWorkAreaChange_moveWindows",
                d.display_or_work_area_change_move_windows,
            ),
            zone_set_change_move_windows: b(
                "fancyzones_zoneSetChange_moveWindows",
                d.zone_set_change_move_windows,
            ),
            app_last_zone_move_windows: b(
                "fancyzones_appLastZone_moveWindows",
                d.app_last_zone_move_windows,
            ),
            open_window_on_active_monitor: b(
                "fancyzones_openWindowOnActiveMonitor",
                d.open_window_on_active_monitor,
            ),
            restore_size: b("fancyzones_restoreSize", d.restore_size),
            quick_layout_switch: b("fancyzones_quickLayoutSwitch", d.quick_layout_switch),
            flash_zones_on_quick_switch: b(
                "fancyzones_flashZonesOnQuickSwitch",
                d.flash_zones_on_quick_switch,
            ),
            use_cursorpos_editor_startupscreen: b(
                "use_cursorpos_editor_startupscreen",
                d.use_cursorpos_editor_startupscreen,
            ),
            show_zones_on_all_monitors: b(
                "fancyzones_show_on_all_monitors",
                d.show_zones_on_all_monitors,
            ),
            span_zones_across_monitors: b(
                "fancyzones_span_zones_across_monitors",
                d.span_zones_across_monitors,
            ),
            make_dragged_window_transparent: b(
                "fancyzones_makeDraggedWindowTransparent",
                d.make_dragged_window_transparent,
            ),
            allow_child_window_snap: b(
                "fancyzones_allowChildWindowSnap",
                d.allow_child_window_snap,
            ),
            allow_popup_window_snap: b(
                "fancyzones_allowPopupWindowSnap",
                d.allow_popup_window_snap,
            ),
            disable_round_corners: b(
                "fancyzones_disableRoundCornersOnSnap",
                d.disable_round_corners,
            ),
            zone_color: color_of(s, "fancyzones_zoneColor", d.zone_color),
            zone_border_color: color_of(s, "fancyzones_zoneBorderColor", d.zone_border_color),
            zone_highlight_color: color_of(
                s,
                "fancyzones_zoneHighlightColor",
                d.zone_highlight_color,
            ),
            zone_number_color: color_of(s, "fancyzones_zoneNumberColor", d.zone_number_color),
            highlight_opacity: s.get_int("fancyzones_highlight_opacity", d.highlight_opacity),
            show_zone_number: b("fancyzones_showZoneNumber", d.show_zone_number),
            system_theme: b("fancyzones_systemTheme", d.system_theme),
            // 布局名标签的位置/颜色/字号/边距/时长由 `style` 读取（拆出以守单文件行数）
            editor_hotkey: hotkey_or(s, "fancyzones_editor_hotkey", d.editor_hotkey),
            window_switching: b("fancyzones_windowSwitching", d.window_switching),
            next_tab_hotkey: hotkey_or(s, "fancyzones_nextTab_hotkey", d.next_tab_hotkey),
            prev_tab_hotkey: hotkey_or(s, "fancyzones_prevTab_hotkey", d.prev_tab_hotkey),
            monitor_rotation: b("fancyzones_monitorRotation", d.monitor_rotation),
            monitor_rotation_hotkey: hotkey_or(
                s,
                "fancyzones_monitorRotation_hotkey",
                d.monitor_rotation_hotkey,
            ),
            find_my_mouse: b("find_my_mouse", d.find_my_mouse),
            find_my_mouse_zoom: fz("find_my_mouse_zoom", d.find_my_mouse_zoom, 150, 500),
            find_my_mouse_duration: fz(
                "find_my_mouse_duration",
                d.find_my_mouse_duration,
                400,
                1600,
            ),
            find_my_mouse_glow: b("find_my_mouse_glow", d.find_my_mouse_glow),
            excluded_apps,
            ..d.clone()
        };
        // 越界忽略而非夹取（对齐上游 `Settings.cpp`）：algorithm 合法 0–3、opacity 上游不校验、
        // 本地按 0–100 越界回落默认。
        cfg.overlapping_algorithm =
            in_range_or(cfg.overlapping_algorithm, 0, 3, d.overlapping_algorithm);
        cfg.highlight_opacity = in_range_or(cfg.highlight_opacity, 0, 100, d.highlight_opacity);
        style::apply(&mut cfg, s);
        cfg
    }
}

#[path = "settings_excluded.rs"]
mod excluded;
#[path = "settings_load_style.rs"]
mod style;
