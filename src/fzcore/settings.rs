//! 本体设置模型：从 `settings.json`（`store::Store`）读取 rust-fancyzones 本体需要的设置项。

use crate::hotkey::Hotkey;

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
    pub mouse_switch: bool,
    pub mouse_middle_click_spanning_multiple_zones: bool,
    pub mouse_wheel_layout_switch: bool,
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
    pub allow_popup_window_snap: bool,
    pub disable_round_corners: bool,
    pub zone_color: (u8, u8, u8),
    pub zone_border_color: (u8, u8, u8),
    pub zone_highlight_color: (u8, u8, u8),
    pub zone_number_color: (u8, u8, u8),
    pub highlight_opacity: i32,
    pub show_zone_number: bool,
    pub system_theme: bool,
    pub layout_name_label_enabled: bool,
    /// 布局名标签位置：对齐上游 7 位置（0 左上、1 顶部居中、2 右上、3 居中、4 左下、5 底部居中、6 右下）。
    pub layout_name_label_placement: i32,
    pub layout_name_label_text_color: (u8, u8, u8),
    pub layout_name_label_background_color: (u8, u8, u8),
    pub layout_name_label_font_size: i32,
    pub layout_name_label_padding: i32,
    /// 布局名标签显示时长（毫秒）。
    pub layout_name_label_duration: i32,
    pub editor_hotkey: Hotkey,
    pub window_switching: bool,
    pub next_tab_hotkey: Hotkey,
    pub prev_tab_hotkey: Hotkey,
    pub monitor_rotation: bool,
    pub monitor_rotation_hotkey: Hotkey,
    /// 寻找鼠标指针：晃动鼠标时在光标处放大显示指针（对齐本仓库新增设置键 `find_my_mouse`）。
    pub find_my_mouse: bool,
    /// 放大倍数（百分比，150–500，默认 300）。
    pub find_my_mouse_zoom: i32,
    /// 静止判定（毫秒，100–800）：指针停止移动多久后缩回原尺寸。
    pub find_my_mouse_duration: i32,
    /// 指针背后是否铺柔和光晕（macOS 没有光晕，默认关）。
    pub find_my_mouse_glow: bool,
    pub excluded_apps: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shift_drag: true,
            mouse_switch: false,
            mouse_middle_click_spanning_multiple_zones: false,
            mouse_wheel_layout_switch: false,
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
            allow_popup_window_snap: false,
            disable_round_corners: false,
            zone_color: (170, 205, 255),
            zone_border_color: (255, 255, 255),
            zone_highlight_color: (0, 140, 255),
            zone_number_color: (0, 0, 0),
            highlight_opacity: 50,
            show_zone_number: true,
            system_theme: true,
            layout_name_label_enabled: true,
            layout_name_label_placement: 1,
            layout_name_label_text_color: (255, 255, 255),
            layout_name_label_background_color: (38, 38, 38),
            layout_name_label_font_size: 36,
            layout_name_label_padding: 12,
            layout_name_label_duration: 1500,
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
            monitor_rotation: false,
            monitor_rotation_hotkey: Hotkey {
                alt: true,
                code: 0x58,
                ..Default::default()
            },
            find_my_mouse: true,
            find_my_mouse_zoom: 300,
            find_my_mouse_duration: 250,
            find_my_mouse_glow: false,
            excluded_apps: Vec::new(),
        }
    }
}

#[path = "settings_load.rs"]
mod settings_load;

#[cfg(test)]
#[path = "settings_find_mouse_tests.rs"]
mod find_mouse_tests;

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
