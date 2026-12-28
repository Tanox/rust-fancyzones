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
            // 位置按九宫格 0–8 解释（0 左上、1 顶部居中、8 右下）；越界值收敛到范围内。
            layout_name_label_placement: s
                .get_int(
                    "fancyzones_layoutNameLabelPlacement",
                    d.layout_name_label_placement,
                )
                .clamp(0, 8),
            layout_name_label_text_color: color_of(
                s,
                "fancyzones_layoutNameLabelTextColor",
                d.layout_name_label_text_color,
            ),
            layout_name_label_background_color: color_of(
                s,
                "fancyzones_layoutNameLabelBackgroundColor",
                d.layout_name_label_background_color,
            ),
            layout_name_label_font_size: s
                .get_int(
                    "fancyzones_layoutNameLabelFontSize",
                    d.layout_name_label_font_size,
                )
                .clamp(8, 128),
            layout_name_label_padding: s
                .get_int(
                    "fancyzones_layoutNameLabelPadding",
                    d.layout_name_label_padding,
                )
                .clamp(0, 64),
            layout_name_label_duration: s
                .get_int(
                    "fancyzones_layoutNameLabelDuration",
                    d.layout_name_label_duration,
                )
                .clamp(300, 10_000),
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
