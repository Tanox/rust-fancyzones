//! 本体设置模型：从 `settings.json`（`store::Store`）读取 FancyZones 本体需要的设置项。

use crate::hotkey::Hotkey;
use crate::store::Store;

/// 十六进制颜色 `#RRGGBB` → (r, g, b)；非法值回退默认色。
pub fn parse_color(text: &str, fallback: (u8, u8, u8)) -> (u8, u8, u8) {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return fallback;
    }
    let parse = |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).ok();
    match (parse(0..2), parse(2..4), parse(4..6)) {
        (Some(r), Some(g), Some(b)) => (r, g, b),
        _ => fallback,
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub shift_drag: bool,
    pub override_snap_hotkeys: bool,
    pub move_window_across_monitors: bool,
    pub move_windows_based_on_position: bool,
    pub overlapping_algorithm: i32,
    pub display_or_work_area_change_move_windows: bool,
    pub zone_set_change_move_windows: bool,
    pub app_last_zone_move_windows: bool,
    pub open_window_on_active_monitor: bool,
    pub restore_size: bool,
    pub quick_layout_switch: bool,
    pub flash_zones_on_quick_switch: bool,
    pub use_cursorpos_editor_startupscreen: bool,
    pub show_zones_on_all_monitors: bool,
    pub span_zones_across_monitors: bool,
    pub make_dragged_window_transparent: bool,
    pub allow_child_window_snap: bool,
    pub disable_round_corners: bool,
    pub zone_color: (u8, u8, u8),
    pub zone_border_color: (u8, u8, u8),
    pub zone_highlight_color: (u8, u8, u8),
    pub zone_number_color: (u8, u8, u8),
    pub highlight_opacity: i32,
    pub show_zone_number: bool,
    pub layout_name_label_enabled: bool,
    pub editor_hotkey: Hotkey,
    pub window_switching: bool,
    pub next_tab_hotkey: Hotkey,
    pub prev_tab_hotkey: Hotkey,
    pub excluded_apps: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shift_drag: true,
            override_snap_hotkeys: false,
            move_window_across_monitors: false,
            move_windows_based_on_position: false,
            overlapping_algorithm: 0,
            display_or_work_area_change_move_windows: true,
            zone_set_change_move_windows: false,
            app_last_zone_move_windows: false,
            open_window_on_active_monitor: false,
            restore_size: false,
            quick_layout_switch: true,
            flash_zones_on_quick_switch: true,
            use_cursorpos_editor_startupscreen: true,
            show_zones_on_all_monitors: false,
            span_zones_across_monitors: false,
            make_dragged_window_transparent: true,
            allow_child_window_snap: false,
            disable_round_corners: false,
            zone_color: (170, 205, 255),
            zone_border_color: (255, 255, 255),
            zone_highlight_color: (0, 140, 255),
            zone_number_color: (0, 0, 0),
            highlight_opacity: 50,
            show_zone_number: true,
            layout_name_label_enabled: true,
            editor_hotkey: Hotkey {
                win: true,
                shift: true,
                code: 0xC0,
                ..Default::default()
            },
            window_switching: true,
            next_tab_hotkey: Hotkey {
                win: true,
                code: 0x22,
                ..Default::default()
            },
            prev_tab_hotkey: Hotkey {
                win: true,
                code: 0x21,
                ..Default::default()
            },
            excluded_apps: Vec::new(),
        }
    }
}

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

impl Settings {
    pub fn load() -> Self {
        Self::from_store(&Store::load())
    }

    pub fn from_store(s: &Store) -> Self {
        let d = Self::default();
        let excluded = s.get_string("fancyzones_excluded_apps", "");
        let excluded_apps = excluded
            .split(['\r', '\n'])
            .map(|line| line.trim().to_ascii_lowercase())
            .filter(|line| !line.is_empty())
            .collect();
        Self {
            shift_drag: s.get_bool("fancyzones_shiftDrag", d.shift_drag),
            override_snap_hotkeys: s
                .get_bool("fancyzones_overrideSnapHotkeys", d.override_snap_hotkeys),
            move_window_across_monitors: s.get_bool(
                "fancyzones_moveWindowAcrossMonitors",
                d.move_window_across_monitors,
            ),
            move_windows_based_on_position: s.get_bool(
                "fancyzones_moveWindowsBasedOnPosition",
                d.move_windows_based_on_position,
            ),
            overlapping_algorithm: s
                .get_int(
                    "fancyzones_overlappingZonesAlgorithm",
                    d.overlapping_algorithm,
                )
                .clamp(0, 3),
            display_or_work_area_change_move_windows: s.get_bool(
                "fancyzones_displayOrWorkAreaChange_moveWindows",
                d.display_or_work_area_change_move_windows,
            ),
            zone_set_change_move_windows: s.get_bool(
                "fancyzones_zoneSetChange_moveWindows",
                d.zone_set_change_move_windows,
            ),
            app_last_zone_move_windows: s.get_bool(
                "fancyzones_appLastZone_moveWindows",
                d.app_last_zone_move_windows,
            ),
            open_window_on_active_monitor: s.get_bool(
                "fancyzones_openWindowOnActiveMonitor",
                d.open_window_on_active_monitor,
            ),
            restore_size: s.get_bool("fancyzones_restoreSize", d.restore_size),
            quick_layout_switch: s.get_bool("fancyzones_quickLayoutSwitch", d.quick_layout_switch),
            flash_zones_on_quick_switch: s.get_bool(
                "fancyzones_flashZonesOnQuickSwitch",
                d.flash_zones_on_quick_switch,
            ),
            use_cursorpos_editor_startupscreen: s.get_bool(
                "use_cursorpos_editor_startupscreen",
                d.use_cursorpos_editor_startupscreen,
            ),
            show_zones_on_all_monitors: s.get_bool(
                "fancyzones_show_on_all_monitors",
                d.show_zones_on_all_monitors,
            ),
            span_zones_across_monitors: s.get_bool(
                "fancyzones_span_zones_across_monitors",
                d.span_zones_across_monitors,
            ),
            make_dragged_window_transparent: s.get_bool(
                "fancyzones_makeDraggedWindowTransparent",
                d.make_dragged_window_transparent,
            ),
            allow_child_window_snap: s
                .get_bool("fancyzones_allowChildWindowSnap", d.allow_child_window_snap),
            disable_round_corners: s.get_bool(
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
            highlight_opacity: s
                .get_int("fancyzones_highlight_opacity", d.highlight_opacity)
                .clamp(0, 100),
            show_zone_number: s.get_bool("fancyzones_showZoneNumber", d.show_zone_number),
            layout_name_label_enabled: s.get_bool(
                "fancyzones_layoutNameLabelEnabled",
                d.layout_name_label_enabled,
            ),
            editor_hotkey: hotkey_or(s, "fancyzones_editor_hotkey", d.editor_hotkey),
            window_switching: s.get_bool("fancyzones_windowSwitching", d.window_switching),
            next_tab_hotkey: hotkey_or(s, "fancyzones_nextTab_hotkey", d.next_tab_hotkey),
            prev_tab_hotkey: hotkey_or(s, "fancyzones_prevTab_hotkey", d.prev_tab_hotkey),
            excluded_apps,
        }
    }

    /// 进程可执行文件名是否在排除列表（忽略大小写，兼容带不带 `.exe`）。
    pub fn is_excluded(&self, exe_name: &str) -> bool {
        let lower = exe_name.to_ascii_lowercase();
        let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
        self.excluded_apps.iter().any(|entry| {
            let item = entry.strip_suffix(".exe").unwrap_or(entry);
            item == stem
        })
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
