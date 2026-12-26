//! 设置面板：Win32 原生控件手工布局（分组框、复选框、滑块、列表、多行编辑、热键框）。

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::Dialogs::{ChooseColorW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW};
use windows::Win32::UI::Controls::{SetScrollInfo, NMHDR};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::applied;
use crate::hotkey::Hotkey;
use crate::i18n;
use crate::layouts::{self, LayoutView};
use crate::monitors::Monitor;
use crate::platform as p;
use crate::store::{self, Store};
use crate::w32::{self, LvColumnW, LvItemW, NmLvCustomDraw, ScrollInfo};

static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);

const WM_DIRTY: u32 = WM_APP + 2;

const ID_SAVE: usize = 100;
const ID_CLOSE: usize = 101;
const ID_OPEN_CFG: usize = 102;
const ID_COLOR: usize = 103;
const ID_APPLY_LAYOUT: usize = 104;
const ID_CHECK_UPDATE: usize = 105;
const ID_TRACK: usize = 110;
const ID_MONITOR: usize = 111;
const ID_LIST: usize = 120;
const ID_EDIT: usize = 130;
const ID_HOTKEY: usize = 140;
const ID_SWATCH: usize = 150;
const ID_COLOR_BASE: usize = 160;
const ID_INT_BASE: usize = 170;
const ID_TOGGLE_BASE: usize = 200;

struct Placement {
    hwnd: HWND,
    group: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    stretch: bool,
}

struct ColorField {
    id: &'static str,
    swatch: HWND,
    color: String,
}

struct IntField {
    id: &'static str,
    edit: HWND,
    default: i32,
    min: i32,
    max: i32,
}

struct Form {
    hwnd: HWND,
    colors: Vec<ColorField>,
    ints: Vec<IntField>,
    dpi: u32,
    scale: f32,
    store: Store,
    scroll: HWND,
    groups: Vec<HWND>,
    group_defs: Vec<(&'static str, i32)>,
    placements: Vec<Placement>,
    scroll_y: i32,
    content_h: i32,
    view_h: i32,
    dirty: bool,
    toggles: Vec<(&'static str, HWND)>,
    edit: HWND,
    track: HWND,
    track_value: HWND,
    swatch: HWND,
    hotkey_box: HWND,
    color: String,
    list: HWND,
    gray: Vec<bool>,
    layout_list: Vec<LayoutView>,
    monitors: Vec<Monitor>,
    monitor_list: HWND,
    btn_apply: HWND,
    font: HFONT,
    mono: HFONT,
    btn_save: HWND,
    btn_close: HWND,
    btn_open: HWND,
    btn_update: HWND,
}

// 开关文案按设置键名走 i18n 词条表，同一份键在四语言里一一对应
const DRAG: [(&str, bool); 7] = [
    ("fancyzones_shiftDrag", true),
    ("fancyzones_mouseSwitch", false),
    ("fancyzones_mouseMiddleClickSpanningMultipleZones", false),
    ("fancyzones_overrideSnapHotkeys", false),
    ("fancyzones_makeDraggedWindowTransparent", true),
    ("fancyzones_allowChildWindowSnap", false),
    ("fancyzones_disableRoundCornersOnSnap", false),
];

const WINDOW_BEHAVIOR: [(&str, bool); 9] = [
    ("fancyzones_zoneSetChange_moveWindows", false),
    ("fancyzones_displayOrWorkAreaChange_moveWindows", true),
    ("fancyzones_appLastZone_moveWindows", false),
    ("fancyzones_openWindowOnActiveMonitor", false),
    ("fancyzones_restoreSize", false),
    ("fancyzones_moveWindowAcrossMonitors", false),
    ("fancyzones_span_zones_across_monitors", false),
    ("fancyzones_show_on_all_monitors", false),
    ("fancyzones_moveWindowsBasedOnPosition", false),
];

const SWITCH: [(&str, bool); 5] = [
    ("fancyzones_quickLayoutSwitch", true),
    ("fancyzones_flashZonesOnQuickSwitch", true),
    ("fancyzones_mouseWheelLayoutSwitch", false),
    ("fancyzones_windowSwitching", true),
    ("fancyzones_monitorRotation", false),
];

const LABEL_TOGGLE: (&str, bool) = ("fancyzones_layoutNameLabelEnabled", true);
const MISC_TOGGLE: (&str, bool) = ("use_cursorpos_editor_startupscreen", true);

const APPEARANCE: [(&str, bool); 2] = [
    ("fancyzones_showZoneNumber", true),
    ("fancyzones_systemTheme", true),
];

impl Form {
    fn px(&self, base: i32) -> i32 {
        (base as f32 * self.scale).round() as i32
    }

    fn build(&mut self) {
        let inst = hinst();
        let scroll = self.scroll;

        let defs: Vec<(&'static str, i32)> = vec![
            (i18n::t("group_drag"), 42 + DRAG.len() as i32 * 28),
            (
                i18n::t("group_window"),
                42 + WINDOW_BEHAVIOR.len() as i32 * 28,
            ),
            (i18n::t("group_switch"), 42 + SWITCH.len() as i32 * 28),
            (i18n::t("group_appearance"), 300),
            (i18n::t("group_layout"), 294),
            (i18n::t("group_excluded"), 170),
            (i18n::t("group_label_name"), 42 + 7 * 30),
            (i18n::t("group_misc"), 42 + 2 * 30),
        ];

        // 先建分组框，保证它们垫在控件下面
        for (index, (title, _)) in defs.iter().enumerate() {
            let hwnd = child(
                scroll,
                w!("BUTTON"),
                title,
                w32::BS_GROUPBOX,
                0,
                500 + index,
                inst,
            );
            p::set_font(hwnd, self.font);
            self.groups.push(hwnd);
        }
        self.group_defs = defs;

        let mut toggle_index = 0usize;
        for (group, items) in [
            (0usize, &DRAG[..]),
            (1, &WINDOW_BEHAVIOR[..]),
            (2, &SWITCH[..]),
        ] {
            for (row, (id, default)) in items.iter().enumerate() {
                let hwnd = self.add_toggle(group, row, id, i18n::t(id), *default, toggle_index);
                toggle_index += 1;
                let _ = hwnd;
            }
        }
        for (row, (id, default)) in APPEARANCE.iter().enumerate() {
            self.add_toggle(3, row, id, i18n::t(id), *default, toggle_index);
            toggle_index += 1;
        }
        let _ = self.add_toggle(
            6,
            0,
            LABEL_TOGGLE.0,
            i18n::t(LABEL_TOGGLE.0),
            LABEL_TOGGLE.1,
            toggle_index,
        );
        toggle_index += 1;
        let _ = self.add_toggle(
            7,
            0,
            MISC_TOGGLE.0,
            i18n::t(MISC_TOGGLE.0),
            MISC_TOGGLE.1,
            toggle_index,
        );

        let color_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_highlight_color"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(color_label, self.font);
        self.placements.push(Placement {
            hwnd: color_label,
            group: 3,
            x: 14,
            y: 82,
            w: 84,
            h: 20,
            stretch: false,
        });

        let swatch = child(scroll, w!("FZSwatch"), "", 0, 0, ID_SWATCH, inst);
        let swatch_state = Box::new(SwatchState {
            color: parse_color(&self.color),
        });
        unsafe { SetWindowLongPtrW(swatch, GWLP_USERDATA, Box::into_raw(swatch_state) as isize) };
        self.swatch = swatch;
        self.placements.push(Placement {
            hwnd: swatch,
            group: 3,
            x: 100,
            y: 79,
            w: 28,
            h: 22,
            stretch: false,
        });

        let color_button = child(
            scroll,
            w!("BUTTON"),
            i18n::t("btn_color"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_COLOR,
            inst,
        );
        p::set_font(color_button, self.font);
        self.placements.push(Placement {
            hwnd: color_button,
            group: 3,
            x: 136,
            y: 77,
            w: 100,
            h: 26,
            stretch: false,
        });

        let opacity_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_opacity"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(opacity_label, self.font);
        self.placements.push(Placement {
            hwnd: opacity_label,
            group: 3,
            x: 14,
            y: 118,
            w: 90,
            h: 20,
            stretch: false,
        });

        let track = child(
            scroll,
            w!("msctls_trackbar32"),
            "",
            w32::TBS_AUTOTICKS | w32::TBS_HORZ | WS_TABSTOP_BIT,
            0,
            ID_TRACK,
            inst,
        );
        w32::send(track, w32::TBM_SETRANGE, 1, (100i32 << 16) as isize);
        w32::send(track, w32::TBM_SETTICFREQ, 10, 0);
        let opacity = self
            .store
            .get_int("fancyzones_highlight_opacity", 50)
            .clamp(0, 100);
        w32::send(track, w32::TBM_SETPOS, 1, opacity as isize);
        self.track = track;
        self.placements.push(Placement {
            hwnd: track,
            group: 3,
            x: 110,
            y: 112,
            w: 230,
            h: 30,
            stretch: false,
        });

        let track_value = child(scroll, w!("STATIC"), "50%", w32::SS_LEFT, 0, 0, inst);
        p::set_font(track_value, self.font);
        self.track_value = track_value;
        self.placements.push(Placement {
            hwnd: track_value,
            group: 3,
            x: 348,
            y: 118,
            w: 50,
            h: 20,
            stretch: false,
        });

        let hotkey_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_hotkey"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(hotkey_label, self.font);
        self.placements.push(Placement {
            hwnd: hotkey_label,
            group: 3,
            x: 14,
            y: 160,
            w: 84,
            h: 20,
            stretch: false,
        });

        let hotkey = child(
            scroll,
            w!("FZHotkey"),
            "",
            WS_TABSTOP_BIT,
            0,
            ID_HOTKEY,
            inst,
        );
        let hotkey_state = Box::new(HotkeyState {
            hotkey: self.store.get_hotkey("fancyzones_editor_hotkey"),
            capturing: false,
            font: self.font,
        });
        unsafe { SetWindowLongPtrW(hotkey, GWLP_USERDATA, Box::into_raw(hotkey_state) as isize) };
        self.hotkey_box = hotkey;
        self.placements.push(Placement {
            hwnd: hotkey,
            group: 3,
            x: 100,
            y: 156,
            w: 210,
            h: 24,
            stretch: false,
        });

        let hint = child(
            scroll,
            w!("STATIC"),
            i18n::t("hint_hotkey"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(hint, self.font);
        self.placements.push(Placement {
            hwnd: hint,
            group: 3,
            x: 318,
            y: 160,
            w: 190,
            h: 20,
            stretch: false,
        });

        // 补齐外观颜色、布局名标签与其它设置（T-5 剩余项）
        self.add_color_row(3, 190, "fancyzones_zoneColor", "#AACDFF");
        self.add_color_row(3, 220, "fancyzones_zoneBorderColor", "#FFFFFF");
        self.add_color_row(3, 250, "fancyzones_zoneNumberColor", "#000000");

        self.add_int_row(6, 50, "fancyzones_layoutNameLabelPlacement", 1, 0, 6);
        self.add_color_row(6, 80, "fancyzones_layoutNameLabelTextColor", "#FFFFFF");
        self.add_color_row(
            6,
            110,
            "fancyzones_layoutNameLabelBackgroundColor",
            "#262626",
        );
        self.add_int_row(6, 140, "fancyzones_layoutNameLabelFontSize", 36, 8, 128);
        self.add_int_row(6, 170, "fancyzones_layoutNameLabelPadding", 12, 0, 64);
        self.add_int_row(
            6,
            200,
            "fancyzones_layoutNameLabelDuration",
            1500,
            300,
            10000,
        );

        self.add_int_row(7, 50, "fancyzones_overlappingZonesAlgorithm", 0, 0, 3);

        // 布局列表
        let list = child(
            scroll,
            w!("SysListView32"),
            "",
            w32::LVS_REPORT | w32::LVS_SINGLESEL | w32::LVS_SHOWSELALWAYS | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_LIST,
            inst,
        );
        p::set_font(list, self.font);
        w32::send(
            list,
            w32::LVM_SETEXTENDEDLISTVIEWSTYLE,
            0,
            w32::LVS_EX_FULLROWSELECT as isize,
        );
        self.list = list;
        self.placements.push(Placement {
            hwnd: list,
            group: 4,
            x: 10,
            y: 22,
            w: 400,
            h: 180,
            stretch: true,
        });

        for (index, (title, width)) in [
            (i18n::t("col_layout"), 180),
            (i18n::t("col_structure"), 120),
            (i18n::t("col_monitors"), 190),
        ]
        .iter()
        .enumerate()
        {
            let mut header: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
            let column = LvColumnW {
                mask: w32::LVCF_TEXT | w32::LVCF_WIDTH | w32::LVCF_SUBITEM,
                cx: *width,
                psz_text: header.as_mut_ptr(),
                i_sub_item: index as i32,
                ..Default::default()
            };
            w32::send(
                list,
                w32::LVM_INSERTCOLUMNW,
                index,
                &column as *const _ as isize,
            );
        }

        self.layout_list = layouts::list_views();
        self.monitors = crate::layout_apply::current_monitors();
        self.refresh_layout_rows();

        // 布局切换：选布局 + 选显示器 -> 写 applied-layouts.json
        let monitor_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_target_monitor"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(monitor_label, self.font);
        self.placements.push(Placement {
            hwnd: monitor_label,
            group: 4,
            x: 10,
            y: 216,
            w: 80,
            h: 20,
            stretch: false,
        });

        let monitor_list = child(
            scroll,
            w!("LISTBOX"),
            "",
            w32::LBS_NOTIFY | WS_VSCROLL_BIT | w32::WS_BORDER | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_MONITOR,
            inst,
        );
        p::set_font(monitor_list, self.font);
        if self.monitors.is_empty() {
            let text = p::wide(i18n::t("no_monitor"));
            w32::send(monitor_list, w32::LB_ADDSTRING, 0, text.as_ptr() as isize);
        } else {
            for monitor in &self.monitors {
                let text = p::wide(&monitor.label());
                w32::send(monitor_list, w32::LB_ADDSTRING, 0, text.as_ptr() as isize);
            }
            w32::send(monitor_list, w32::LB_SETCURSEL, 0, 0);
        }
        self.monitor_list = monitor_list;
        self.placements.push(Placement {
            hwnd: monitor_list,
            group: 4,
            x: 90,
            y: 208,
            w: 190,
            h: 70,
            stretch: false,
        });

        let apply_button = child(
            scroll,
            w!("BUTTON"),
            i18n::t("btn_apply_layout"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_APPLY_LAYOUT,
            inst,
        );
        p::set_font(apply_button, self.font);
        self.btn_apply = apply_button;
        self.placements.push(Placement {
            hwnd: apply_button,
            group: 4,
            x: 292,
            y: 208,
            w: 140,
            h: 28,
            stretch: false,
        });

        // 排除应用（多行 TextBox 只认 \r\n）
        let edit = child(
            scroll,
            w!("EDIT"),
            "",
            w32::ES_MULTILINE
                | w32::ES_AUTOVSCROLL
                | w32::ES_WANTRETURN
                | WS_VSCROLL_BIT
                | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_EDIT,
            inst,
        );
        p::set_font(edit, self.mono);
        let apps = self.store.get_string("fancyzones_excluded_apps", "");
        let text = apps
            .split(['\r', '\n'])
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\r\n");
        let text_w = p::wide(&text);
        unsafe {
            let _ = SetWindowTextW(edit, PCWSTR(text_w.as_ptr()));
        };
        self.edit = edit;
        self.placements.push(Placement {
            hwnd: edit,
            group: 5,
            x: 10,
            y: 22,
            w: 400,
            h: 140,
            stretch: true,
        });

        // 底部按钮
        self.btn_save = child(
            self.hwnd,
            w!("BUTTON"),
            i18n::t("btn_save"),
            WS_TABSTOP_BIT,
            0,
            ID_SAVE,
            inst,
        );
        self.btn_close = child(
            self.hwnd,
            w!("BUTTON"),
            i18n::t("btn_close"),
            WS_TABSTOP_BIT,
            0,
            ID_CLOSE,
            inst,
        );
        self.btn_open = child(
            self.hwnd,
            w!("BUTTON"),
            i18n::t("btn_open_cfg"),
            WS_TABSTOP_BIT,
            0,
            ID_OPEN_CFG,
            inst,
        );
        for button in [self.btn_save, self.btn_close, self.btn_open] {
            p::set_font(button, self.font);
        }
        self.btn_update = child(
            self.hwnd,
            w!("BUTTON"),
            i18n::t("btn_check_update"),
            WS_TABSTOP_BIT,
            0,
            ID_CHECK_UPDATE,
            inst,
        );
        p::set_font(self.btn_update, self.font);

        // Win32 新建子窗口会压在同级下层，分组框必须先建也仍要显式压到底，
        // 否则会把后来创建的复选框盖住（面板看起来一片空白）。
        for group in &self.groups {
            unsafe {
                let _ = SetWindowPos(
                    *group,
                    Some(HWND_BOTTOM),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }

        self.sync_track_label();
    }

    fn add_toggle(
        &mut self,
        group: usize,
        row: usize,
        id: &'static str,
        label: &str,
        default: bool,
        index: usize,
    ) -> HWND {
        let inst = hinst();
        let hwnd = child(
            self.scroll,
            w!("BUTTON"),
            label,
            w32::BS_AUTOCHECKBOX | WS_TABSTOP_BIT,
            0,
            ID_TOGGLE_BASE + index,
            inst,
        );
        p::set_font(hwnd, self.font);
        let checked = self.store.get_bool(id, default);
        w32::send(hwnd, BM_SETCHECK, if checked { 1 } else { 0 }, 0);
        self.toggles.push((id, hwnd));
        self.placements.push(Placement {
            hwnd,
            group,
            x: 14,
            y: 20 + row as i32 * 28,
            w: 200,
            h: 22,
            stretch: true,
        });
        hwnd
    }

    fn add_color_row(&mut self, group: usize, y: i32, id: &'static str, default_hex: &str) {
        let inst = hinst();
        let label = child(
            self.scroll,
            w!("STATIC"),
            i18n::t(id),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(label, self.font);
        self.placements.push(Placement {
            hwnd: label,
            group,
            x: 14,
            y: y + 2,
            w: 180,
            h: 20,
            stretch: false,
        });
        let color = self.store.get_string(id, default_hex);
        let swatch = child(self.scroll, w!("FZSwatch"), "", 0, 0, ID_SWATCH, inst);
        let swatch_state = Box::new(SwatchState {
            color: parse_color(&color),
        });
        unsafe { SetWindowLongPtrW(swatch, GWLP_USERDATA, Box::into_raw(swatch_state) as isize) };
        self.placements.push(Placement {
            hwnd: swatch,
            group,
            x: 200,
            y,
            w: 28,
            h: 22,
            stretch: false,
        });
        let index = self.colors.len();
        let button = child(
            self.scroll,
            w!("BUTTON"),
            i18n::t("btn_pick_color"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_COLOR_BASE + index,
            inst,
        );
        p::set_font(button, self.font);
        self.placements.push(Placement {
            hwnd: button,
            group,
            x: 236,
            y: y - 2,
            w: 110,
            h: 26,
            stretch: false,
        });
        self.colors.push(ColorField { id, swatch, color });
    }

    fn add_int_row(
        &mut self,
        group: usize,
        y: i32,
        id: &'static str,
        default: i32,
        min: i32,
        max: i32,
    ) {
        let inst = hinst();
        let label = child(
            self.scroll,
            w!("STATIC"),
            i18n::t(id),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(label, self.font);
        self.placements.push(Placement {
            hwnd: label,
            group,
            x: 14,
            y: y + 2,
            w: 180,
            h: 20,
            stretch: false,
        });
        let index = self.ints.len();
        let edit = child(
            self.scroll,
            w!("EDIT"),
            "",
            w32::ES_NUMBER | w32::ES_AUTOHSCROLL | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_INT_BASE + index,
            inst,
        );
        p::set_font(edit, self.font);
        let value = self.store.get_int(id, default).clamp(min, max);
        let text = p::wide(&value.to_string());
        unsafe {
            let _ = SetWindowTextW(edit, PCWSTR(text.as_ptr()));
        }
        self.placements.push(Placement {
            hwnd: edit,
            group,
            x: 200,
            y,
            w: 90,
            h: 24,
            stretch: false,
        });
        self.ints.push(IntField {
            id,
            edit,
            default,
            min,
            max,
        });
    }

    fn sync_track_label(&self) {
        if self.track.0.is_null() || self.track_value.0.is_null() {
            return;
        }
        let pos = w32::send(self.track, w32::TBM_GETPOS, 0, 0) as i32;
        let text = p::wide(&format!("{pos}%"));
        unsafe {
            let _ = SetWindowTextW(self.track_value, PCWSTR(text.as_ptr()));
        };
    }

    fn layout(&mut self) {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rect);
        };
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;

        let bar = self.px(52);
        let view_h = (height - bar).max(0);
        self.view_h = view_h;

        unsafe {
            let _ = SetWindowPos(
                self.scroll,
                None,
                0,
                0,
                width,
                view_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }

        let pad = self.px(10);
        let bw = self.px(110);
        let bw2 = self.px(80);
        let bh = self.px(30);
        let by = view_h + (bar - bh) / 2;
        unsafe {
            let _ = SetWindowPos(
                self.btn_close,
                None,
                width - pad - bw2,
                by,
                bw2,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.btn_save,
                None,
                width - pad - bw2 - self.px(8) - bw,
                by,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.btn_open,
                None,
                pad,
                by,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.btn_update,
                None,
                pad + bw + self.px(8),
                by,
                self.px(130),
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }

        let padx = self.px(14);
        let pady = self.px(10);
        let gap = self.px(10);
        let content_w = (width - padx * 2).max(self.px(220));

        let mut group_tops: Vec<i32> = Vec::new();
        let mut group_heights: Vec<i32> = Vec::new();
        let mut y = pady;
        for (_, h) in &self.group_defs {
            group_tops.push(y);
            group_heights.push(self.px(*h));
            y += self.px(*h) + gap;
        }
        self.content_h = if group_tops.is_empty() {
            0
        } else {
            y - gap + pady
        };

        for (index, hwnd) in self.groups.iter().enumerate() {
            let top = group_tops[index] - self.scroll_y;
            unsafe {
                let _ = SetWindowPos(
                    *hwnd,
                    None,
                    padx,
                    top,
                    content_w,
                    group_heights[index],
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }

        for item in &self.placements {
            let top = group_tops[item.group] - self.scroll_y + self.px(item.y);
            let x = padx + self.px(item.x);
            let w = if item.stretch {
                content_w - self.px(item.x) * 2
            } else {
                self.px(item.w)
            };
            let h = self.px(item.h);
            unsafe {
                let _ = SetWindowPos(item.hwnd, None, x, top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }

        // 控件是整块搬过去的：原位置留下的像素没人擦，会把旧文字留在面板上。
        // 容器（不裁剪子窗口）先把自己整片补一遍底色，再让分组框和控件各自重画。
        unsafe {
            let _ = InvalidateRect(Some(self.scroll), None, true);
            let _ = UpdateWindow(self.scroll);
            for hwnd in self
                .groups
                .iter()
                .copied()
                .chain(self.placements.iter().map(|item| item.hwnd))
            {
                let _ = InvalidateRect(Some(hwnd), None, true);
                let _ = UpdateWindow(hwnd);
            }
            // 表头是 ListView 自己的子窗口，只画文字不擦底色：滚动后会被窗体上方残留的像素顶出来，
            // 看到颜色值、热键之类的旧文字混在「布局 / 结构 / 用于显示器」里。单独补一次重画。
            let header = HWND(w32::send(self.list, w32::LVM_GETHEADER, 0, 0) as *mut _);
            if !header.0.is_null() {
                let _ = InvalidateRect(Some(header), None, true);
                let _ = UpdateWindow(header);
            }
        }

        let info = ScrollInfo {
            cb_size: std::mem::size_of::<ScrollInfo>() as u32,
            f_mask: w32::SIF_RANGE | w32::SIF_PAGE | w32::SIF_POS,
            n_min: 0,
            n_max: self.content_h.max(0),
            n_page: view_h.max(0) as u32,
            n_pos: self.scroll_y,
            n_track_pos: 0,
        };
        unsafe {
            SetScrollInfo(
                self.scroll,
                SB_VERT,
                &info as *const ScrollInfo as *const SCROLLINFO,
                true,
            );
            // 子控件是搬过去的，不是重绘出来的；不强制整片重画就会看到滚动前的残影
            let _ = RedrawWindow(
                Some(self.scroll),
                None,
                None,
                RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_ERASE | RDW_UPDATENOW,
            );
        }
    }

    fn scroll_by(&mut self, delta: i32) {
        let max = (self.content_h - self.view_h).max(0);
        let next = (self.scroll_y + delta).clamp(0, max);
        if next != self.scroll_y {
            self.scroll_y = next;
            self.layout();
        }
    }

    fn choose_color(&self, current: &str) -> Option<(String, COLORREF)> {
        let mut custom = [COLORREF(0x00FF_FFFF); 16];
        let mut dialog = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.hwnd,
            rgbResult: parse_color(current),
            lpCustColors: custom.as_mut_ptr(),
            Flags: windows::Win32::UI::Controls::Dialogs::CHOOSECOLOR_FLAGS(
                CC_RGBINIT.0 | CC_FULLOPEN.0,
            ),
            ..Default::default()
        };
        if !unsafe { ChooseColorW(&mut dialog) }.as_bool() {
            return None;
        }
        let rgb = dialog.rgbResult.0;
        let r = rgb & 0xFF;
        let g = (rgb >> 8) & 0xFF;
        let b = (rgb >> 16) & 0xFF;
        Some((format!("#{r:02X}{g:02X}{b:02X}"), dialog.rgbResult))
    }

    fn pick_color(&mut self) {
        let Some((hex, rgb)) = self.choose_color(&self.color.clone()) else {
            return;
        };
        self.color = hex;
        swatch_set(self.swatch, rgb);
        self.dirty = true;
    }

    fn pick_color_at(&mut self, index: usize) {
        let Some(field) = self.colors.get(index) else {
            return;
        };
        let Some((hex, rgb)) = self.choose_color(&field.color) else {
            return;
        };
        if let Some(field) = self.colors.get_mut(index) {
            field.color = hex;
            swatch_set(field.swatch, rgb);
            self.dirty = true;
        }
    }

    fn save(&mut self) {
        for (id, hwnd) in &self.toggles {
            let checked = w32::send(*hwnd, BM_GETCHECK, 0, 0) == w32::BST_CHECKED_VALUE;
            self.store.set_bool(id, checked);
        }
        self.store
            .set_string("fancyzones_zoneHighlightColor", &self.color);
        for field in &self.colors {
            self.store.set_string(field.id, &field.color);
        }
        for field in &self.ints {
            let value = window_text(field.edit)
                .trim()
                .parse::<i32>()
                .unwrap_or(field.default)
                .clamp(field.min, field.max);
            self.store.set_int(field.id, value);
            let text = p::wide(&value.to_string());
            unsafe {
                let _ = SetWindowTextW(field.edit, PCWSTR(text.as_ptr()));
            }
        }

        let pos = w32::send(self.track, w32::TBM_GETPOS, 0, 0) as i32;
        self.store.set_int("fancyzones_highlight_opacity", pos);

        let hotkey = hotkey_get(self.hotkey_box);
        let current_hotkey = self.store.get_hotkey("fancyzones_editor_hotkey");
        if let Err(conflict) = crate::hotkey_probe::check_change(&current_hotkey, &hotkey) {
            p::msg(
                Some(self.hwnd),
                &conflict,
                i18n::t("app_title"),
                MB_OK | MB_ICONWARNING,
            );
            return;
        }
        if hotkey.code != 0 {
            self.store.set_hotkey("fancyzones_editor_hotkey", &hotkey);
        }

        let joined = window_text(self.edit)
            .split('\n')
            .map(|line| line.trim_end_matches('\r').trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\r");
        self.store.set_string("fancyzones_excluded_apps", &joined);

        match self.store.save() {
            Ok(()) => {
                self.dirty = false;
                p::msg(
                    Some(self.hwnd),
                    i18n::t("save_ok"),
                    i18n::t("app_title"),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            Err(err) => {
                p::msg(
                    Some(self.hwnd),
                    &i18n::tf("save_failed", &[&err.to_string()]),
                    i18n::t("app_title"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
    }

    fn restyle(&mut self) {
        let old_font = self.font;
        let old_mono = self.mono;
        self.font = p::font("Microsoft YaHei UI", 9.0, self.dpi, false);
        self.mono = p::font("Consolas", 9.0, self.dpi, false);

        let mut targets: Vec<(HWND, bool)> = self
            .placements
            .iter()
            .map(|p| (p.hwnd, p.hwnd == self.edit))
            .collect();
        targets.extend(self.groups.iter().map(|h| (*h, false)));
        targets.extend([
            (self.btn_save, false),
            (self.btn_close, false),
            (self.btn_open, false),
            (self.btn_update, false),
        ]);
        for (hwnd, mono) in targets {
            p::set_font(hwnd, if mono { self.mono } else { self.font });
        }

        hotkey_state(self.hotkey_box).font = self.font;

        unsafe {
            let _ = DeleteObject(old_font.into());
            let _ = DeleteObject(old_mono.into());
        }
    }

    fn refresh_layout_rows(&mut self) {
        let list = self.list;
        w32::send(list, w32::LVM_DELETEALLITEMS, 0, 0);
        self.gray.clear();
        if self.layout_list.is_empty() {
            insert_row(list, 0, &[i18n::t("no_custom_layout"), "", ""]);
            self.gray.push(true);
            return;
        }
        for (index, layout) in self.layout_list.iter().enumerate() {
            insert_row(
                list,
                index,
                &[&layout.name, &layout.geometry, &layout.applied_to],
            );
            let gray = layout.applied_count == 0;
            self.gray.push(gray);
        }
    }

    fn apply_selected_layout(&mut self) {
        let selected = w32::send(
            self.list,
            w32::LVM_GETNEXTITEM,
            usize::MAX,
            w32::LVNI_SELECTED,
        );
        if selected < 0 {
            p::msg(
                Some(self.hwnd),
                i18n::t("select_layout_first"),
                i18n::t("layout_title"),
                MB_OK | MB_ICONWARNING,
            );
            return;
        }
        let layout = match self.layout_list.get(selected as usize) {
            Some(layout) => layout.clone(),
            None => return,
        };
        let picked = w32::send(self.monitor_list, w32::LB_GETCURSEL, 0, 0);
        let monitor = if picked >= 0 {
            self.monitors.get(picked as usize).cloned()
        } else {
            None
        };
        let Some(monitor) = monitor else {
            p::msg(
                Some(self.hwnd),
                i18n::t("select_monitor_first"),
                i18n::t("layout_title"),
                MB_OK | MB_ICONWARNING,
            );
            return;
        };

        match applied::apply_layout(&layout, &monitor) {
            Ok(message) => {
                self.layout_list = layouts::list_views();
                self.refresh_layout_rows();
                p::msg(
                    Some(self.hwnd),
                    &i18n::tf("apply_hint", &[message.as_str()]),
                    i18n::t("layout_title"),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            Err(err) => {
                p::msg(
                    Some(self.hwnd),
                    &i18n::tf("apply_failed", &[&err]),
                    i18n::t("layout_title"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
    }

    fn list_double_click(&self) {
        let editor = format!("{}\\PowerToys.FancyZonesEditor.exe", p::exe_dir());
        if std::path::Path::new(&editor).exists() {
            p::shell_open(&editor, Some(&p::exe_dir()));
        }
    }
}

const WS_TABSTOP_BIT: u32 = 0x0001_0000;
const WS_VSCROLL_BIT: u32 = 0x0020_0000;
const WS_EX_CLIENTEDGE_BIT: u32 = 0x0000_0200;

fn hinst() -> HINSTANCE {
    unsafe { HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0) }
}

fn child(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    style_bits: u32,
    ex: u32,
    id: usize,
    inst: HINSTANCE,
) -> HWND {
    let text_w = p::wide(text);
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(ex),
            class,
            PCWSTR(text_w.as_ptr()),
            w32::style(style_bits | w32::WS_CHILD | w32::WS_VISIBLE | w32::WS_CLIPSIBLINGS),
            0,
            0,
            10,
            10,
            Some(parent),
            Some(HMENU(id as *mut c_void)),
            Some(inst),
            None,
        )
        .unwrap_or_default()
    }
}

fn insert_row(list: HWND, index: usize, cells: &[&str]) {
    if cells.is_empty() {
        return;
    }
    let mut first: Vec<u16> = cells[0].encode_utf16().chain(std::iter::once(0)).collect();
    let item = LvItemW {
        mask: w32::LVIF_TEXT,
        i_item: index as i32,
        i_sub_item: 0,
        psz_text: first.as_mut_ptr(),
        ..Default::default()
    };
    w32::send(list, w32::LVM_INSERTITEMW, 0, &item as *const _ as isize);

    for (sub, text) in cells.iter().enumerate().skip(1) {
        let mut buf: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let sub_item = LvItemW {
            i_sub_item: sub as i32,
            psz_text: buf.as_mut_ptr(),
            ..Default::default()
        };
        w32::send(
            list,
            w32::LVM_SETITEMTEXTW,
            index,
            &sub_item as *const _ as isize,
        );
    }
}

fn window_text(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..copied as usize])
}

fn parse_color(text: &str) -> COLORREF {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(value) = u32::from_str_radix(hex, 16) {
            let r = (value >> 16) & 0xFF;
            let g = (value >> 8) & 0xFF;
            let b = value & 0xFF;
            return COLORREF(r | (g << 8) | (b << 16));
        }
    }
    // 默认 #008CFF
    COLORREF(0x00FF_8C00)
}

// ------------------------------------------------------------ 热键框

struct HotkeyState {
    hotkey: Hotkey,
    capturing: bool,
    font: HFONT,
}

fn hotkey_state(hwnd: HWND) -> &'static mut HotkeyState {
    unsafe { &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyState) }
}

fn hotkey_get(hwnd: HWND) -> Hotkey {
    if hwnd.0.is_null() {
        return Hotkey::default();
    }
    hotkey_state(hwnd).hotkey
}

fn modifier_down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) as u16 & 0x8000 != 0 }
}

unsafe extern "system" fn hotkey_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_LBUTTONDOWN => {
            state.capturing = true;
            let _ = SetFocus(Some(hwnd));
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_SETFOCUS => {
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            state.capturing = false;
            w32::invalidate(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN if state.capturing => {
            let vk = wparam.0 as i32;
            if vk == 0 || (0x10..=0x12).contains(&vk) || vk == 0x5B || vk == 0x5C {
                w32::invalidate(hwnd);
                return LRESULT(0);
            }
            // Win 键不在按键消息的修饰位里，只能查实时键盘状态
            state.hotkey = Hotkey {
                win: modifier_down(0x5B) || modifier_down(0x5C),
                ctrl: modifier_down(0x11),
                alt: modifier_down(0x12),
                shift: modifier_down(0x10),
                code: vk,
            };
            state.capturing = false;
            w32::invalidate(hwnd);
            w32::post(GetParent(hwnd).unwrap_or_default(), WM_DIRTY, 0, 0);
            LRESULT(0)
        }
        WM_GETDLGCODE => LRESULT(4), // DLGC_WANTALLKEYS
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);

            let background = CreateSolidBrush(COLORREF(0x00FF_FFFF));
            FillRect(hdc, &rect, background);
            let _ = DeleteObject(background.into());

            let border_color = if state.capturing {
                COLORREF(0x00D7_7800)
            } else {
                COLORREF(0x00AA_AAAA)
            };
            let border = CreateSolidBrush(border_color);
            FrameRect(hdc, &rect, border);
            let _ = DeleteObject(border.into());

            let text = if state.capturing {
                i18n::t("hotkey_capturing").to_string()
            } else {
                state.hotkey.describe()
            };
            let mut inner = rect;
            inner.left += 6;
            inner.right -= 6;
            let mut buf: Vec<u16> = text.encode_utf16().collect();

            let _ = SetBkMode(hdc, TRANSPARENT);
            let gray = state.hotkey.code == 0 && !state.capturing;
            let _ = SetTextColor(
                hdc,
                if gray {
                    COLORREF(0x0060_6060)
                } else {
                    COLORREF(0)
                },
            );
            let old = SelectObject(hdc, state.font.into());
            DrawTextW(
                hdc,
                &mut buf,
                &mut inner,
                w32::draw_text_format(
                    w32::DT_LEFT | w32::DT_VCENTER | w32::DT_SINGLELINE | w32::DT_END_ELLIPSIS,
                ),
            );
            SelectObject(hdc, old);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = Box::from_raw(ptr);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ------------------------------------------------------------ 颜色样例块

struct SwatchState {
    color: COLORREF,
}

fn swatch_set(hwnd: HWND, color: COLORREF) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SwatchState;
        if ptr.is_null() {
            return;
        }
        (*ptr).color = color;
    }
    w32::invalidate(hwnd);
}

unsafe extern "system" fn swatch_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SwatchState;
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT if !ptr.is_null() => {
            let state = &*ptr;
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let brush = CreateSolidBrush(state.color);
            FillRect(hdc, &rect, brush);
            let _ = DeleteObject(brush.into());
            let border = CreateSolidBrush(COLORREF(0x00AA_AAAA));
            FrameRect(hdc, &rect, border);
            let _ = DeleteObject(border.into());
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY if !ptr.is_null() => {
            let _ = Box::from_raw(ptr);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ------------------------------------------------------------ 滚动容器

unsafe extern "system" fn scroll_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = GetParent(hwnd).unwrap_or_default();
    let form_ptr = GetWindowLongPtrW(parent, GWLP_USERDATA) as *mut Form;
    if form_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let form = &mut *form_ptr;

    match msg {
        WM_VSCROLL => {
            let code = (wparam.0 & 0xFFFF) as i32;
            let line = form.px(28);
            let page = form.view_h;
            if code == SB_LINEUP.0 {
                form.scroll_by(-line);
            } else if code == SB_LINEDOWN.0 {
                form.scroll_by(line);
            } else if code == SB_PAGEUP.0 {
                form.scroll_by(-page);
            } else if code == SB_PAGEDOWN.0 {
                form.scroll_by(page);
            } else if code == SB_THUMBTRACK.0 || code == SB_THUMBPOSITION.0 {
                let mut info = ScrollInfo {
                    cb_size: std::mem::size_of::<ScrollInfo>() as u32,
                    f_mask: w32::SIF_TRACKPOS,
                    ..Default::default()
                };
                let _ = GetScrollInfo(
                    hwnd,
                    SB_VERT,
                    &mut info as *mut ScrollInfo as *mut SCROLLINFO,
                );
                let target = info.n_track_pos;
                form.scroll_by(target - form.scroll_y);
            } else if code == SB_TOP.0 {
                form.scroll_by(-form.content_h);
            } else if code == SB_BOTTOM.0 {
                form.scroll_by(form.content_h);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            let notches = delta / 120;
            let step = -notches * form.px(60);
            form.scroll_by(step);
            LRESULT(0)
        }
        // 子控件都挂在滚动容器下，按钮/编辑框/列表的通知先到容器，必须转交窗体处理
        WM_COMMAND | WM_NOTIFY | WM_HSCROLL | WM_DIRTY => {
            SendMessageW(parent, msg, Some(wparam), Some(lparam))
        }
        WM_CTLCOLORSTATIC => {
            // 用不透明底色：列表表头也是走这个消息，透明模式会把下面一行的文字透出来。
            let hdc = HDC(wparam.0 as *mut c_void);
            let _ = SetBkMode(hdc, OPAQUE);
            LRESULT(GetSysColorBrush(COLOR_BTNFACE).0 as isize)
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let _ = SetBkMode(hdc, OPAQUE);
            LRESULT(GetSysColorBrush(COLOR_WINDOW).0 as isize)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn track_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_MOUSEWHEEL {
        // 原生 TrackBar 会把滚轮当成改值，转交给滚动容器
        let parent = GetParent(hwnd).unwrap_or_default();
        SendMessageW(parent, WM_MOUSEWHEEL, Some(wparam), Some(lparam));
        return LRESULT(0);
    }
    let old = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if old != 0 {
        let proc: WNDPROC = std::mem::transmute(old);
        return CallWindowProcW(proc, hwnd, msg, wparam, lparam);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

// ------------------------------------------------------------ 窗体

unsafe extern "system" fn form_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Form;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let form = &mut *ptr;

    match msg {
        WM_SIZE => {
            form.layout();
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = form.px(520);
            info.ptMinTrackSize.y = form.px(520);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            form.dpi = (wparam.0 & 0xFFFF) as u32;
            form.scale = form.dpi as f32 / 96.0;
            form.restyle();
            let rect = &*(lparam.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            form.layout();
            LRESULT(0)
        }
        WM_DIRTY => {
            form.dirty = true;
            LRESULT(0)
        }
        WM_HSCROLL => {
            form.sync_track_label();
            form.dirty = true;
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == ID_SAVE {
                form.save();
            } else if id == ID_CLOSE {
                SendMessageW(hwnd, WM_CLOSE, Some(WPARAM(0)), Some(LPARAM(0)));
            } else if id == ID_CHECK_UPDATE {
                crate::update_ui::request_check(false);
            } else if id == ID_OPEN_CFG {
                let file = store::settings_file();
                if !file.exists() {
                    p::msg(
                        Some(hwnd),
                        i18n::t("no_settings_yet"),
                        i18n::t("app_title"),
                        MB_OK | MB_ICONWARNING,
                    );
                } else {
                    p::shell_open(&file.to_string_lossy(), None);
                }
            } else if id == ID_COLOR {
                form.pick_color();
            } else if id >= ID_COLOR_BASE
                && id < ID_COLOR_BASE + form.colors.len()
                && code == w32::BN_CLICKED
            {
                form.pick_color_at(id - ID_COLOR_BASE);
            } else if id == ID_APPLY_LAYOUT {
                form.apply_selected_layout();
            } else if (id == ID_EDIT && code == w32::EN_CHANGE)
                || (id >= ID_INT_BASE
                    && id < ID_INT_BASE + form.ints.len()
                    && code == w32::EN_CHANGE)
                || (id >= ID_TOGGLE_BASE && code == w32::BN_CLICKED)
            {
                form.dirty = true;
            }
            LRESULT(0)
        }
        WM_NOTIFY => {
            let header = &*(lparam.0 as *const NMHDR);
            if header.hwndFrom == form.list {
                if header.code == w32::NM_DBLCLK_CODE {
                    form.list_double_click();
                    return LRESULT(0);
                }
                if header.code == w32::NM_CUSTOMDRAW_CODE {
                    let draw = &mut *(lparam.0 as *mut NmLvCustomDraw);
                    if draw.nmcd.dw_draw_stage == w32::CDDS_PREPAINT_VALUE {
                        return LRESULT(w32::CDRF_NOTIFYITEMDRAW);
                    }
                    if draw.nmcd.dw_draw_stage == w32::CDDS_ITEMPREPAINT_VALUE {
                        let index = draw.nmcd.dw_item_spec;
                        if form.gray.get(index).copied().unwrap_or(false) {
                            draw.clr_text = 0x0080_8080;
                            return LRESULT(w32::CDRF_NEWFONT);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            if form.dirty {
                let answer = p::msg(
                    Some(hwnd),
                    i18n::t("unsaved_ask"),
                    i18n::t("app_title"),
                    MB_YESNOCANCEL | MB_ICONQUESTION,
                );
                if answer == IDCANCEL {
                    return LRESULT(0);
                }
                if answer == IDYES {
                    form.save();
                }
            }
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            SETTINGS_HWND.store(0, Ordering::SeqCst);
            let _ = DeleteObject(form.font.into());
            let _ = DeleteObject(form.mono.into());
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
            LRESULT(1)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn register_classes(inst: HINSTANCE) {
    unsafe {
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let classes: [(&str, WNDPROC); 4] = [
            ("FancyZonesSettingsWnd", Some(form_proc)),
            ("FZScroll", Some(scroll_proc)),
            ("FZHotkey", Some(hotkey_proc)),
            ("FZSwatch", Some(swatch_proc)),
        ];
        for (name, proc) in classes {
            let class_name = p::wide(name);
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
                lpfnWndProc: proc,
                hInstance: inst,
                hCursor: cursor,
                hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc);
        }
    }
}

pub fn open() -> bool {
    let existing = SETTINGS_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        let hwnd = HWND(existing as *mut c_void);
        unsafe {
            if IsWindow(Some(hwnd)).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
                return true;
            }
        }
    }

    let inst = hinst();
    register_classes(inst);

    let class_name = p::wide("FancyZonesSettingsWnd");
    let title = p::wide(i18n::t("app_title"));
    let hwnd = unsafe {
        match CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            w32::style(0x00CE_0000), // WS_OVERLAPPEDWINDOW 去掉 WS_MAXIMIZEBOX
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            560,
            680,
            None,
            None,
            Some(inst),
            None,
        ) {
            Ok(h) => h,
            Err(_) => return false,
        }
    };

    let dpi = p::dpi_of(hwnd);

    let scroll_name = p::wide("FZScroll");
    let scroll = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PCWSTR(scroll_name.as_ptr()),
            PCWSTR::null(),
            // 注意：这里不能加 WS_CLIPCHILDREN。分组框是 BS_GROUPBOX（自身不画内部底色），
            // 控件搬走后那块区域只能靠容器自己补底色；一旦裁剪掉子窗口区域就会留下残影。
            w32::style(w32::WS_CHILD | w32::WS_VISIBLE | w32::WS_VSCROLL | WS_TABSTOP_BIT),
            0,
            0,
            100,
            100,
            Some(hwnd),
            Some(HMENU(std::ptr::dangling_mut::<c_void>())),
            Some(inst),
            None,
        )
        .unwrap_or_default()
    };

    let store = Store::load();
    let color = store.get_string("fancyzones_zoneHighlightColor", "#008CFF");

    let form = Box::new(Form {
        hwnd,
        colors: Vec::new(),
        ints: Vec::new(),
        dpi,
        scale: dpi as f32 / 96.0,
        store,
        scroll,
        groups: Vec::new(),
        group_defs: Vec::new(),
        placements: Vec::new(),
        scroll_y: 0,
        content_h: 0,
        view_h: 0,
        dirty: false,
        toggles: Vec::new(),
        edit: HWND::default(),
        track: HWND::default(),
        track_value: HWND::default(),
        swatch: HWND::default(),
        hotkey_box: HWND::default(),
        color,
        list: HWND::default(),
        gray: Vec::new(),
        layout_list: Vec::new(),
        monitors: Vec::new(),
        monitor_list: HWND::default(),
        btn_apply: HWND::default(),
        font: p::font("Microsoft YaHei UI", 9.0, dpi, false),
        mono: p::font("Consolas", 9.0, dpi, false),
        btn_save: HWND::default(),
        btn_close: HWND::default(),
        btn_open: HWND::default(),
        btn_update: HWND::default(),
    });

    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(form) as isize);
    }
    let form = unsafe { &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Form) };
    form.build();

    // 滑块拦下滚轮，否则滚动面板时会误改不透明度
    unsafe {
        let old = GetWindowLongPtrW(form.track, GWLP_USERDATA);
        let _ = old;
        SetWindowLongPtrW(
            form.track,
            GWLP_USERDATA,
            track_proc as *const () as usize as isize,
        );
    }

    SETTINGS_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

    unsafe {
        let width = (560.0 * dpi as f32 / 96.0) as i32;
        let height = (680.0 * dpi as f32 / 96.0) as i32;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let _ = SetWindowPos(
            hwnd,
            None,
            (screen_w - width) / 2,
            (screen_h - height) / 2,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );

        form.layout();
        form.scroll_y = 0;
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        // 焦点交给滚动容器，避免第一个复选框抢焦点把页面拽下去
        let _ = SetFocus(Some(form.scroll));
        form.layout();
    }

    true
}

/// 让 Tab / Enter 在面板里按对话框规则走。返回 true 表示消息已被消费。
pub fn dispatch_dialog_message(msg: &mut MSG) -> bool {
    let value = SETTINGS_HWND.load(Ordering::SeqCst);
    if value == 0 {
        return false;
    }
    let hwnd = HWND(value as *mut c_void);
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return false;
        }
        IsDialogMessageW(hwnd, msg).as_bool()
    }
}
