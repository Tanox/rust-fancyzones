//! 设置面板构建入口：分组框、开关列表与各分区构建调度。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::widgets::{child, hinst};
use super::{
    Form, APPEARANCE, DRAG, ID_CHECK_UPDATE, ID_CLOSE, ID_OPEN_CFG, ID_SAVE, LABEL_TOGGLE,
    MISC_TOGGLE, SWITCH, WINDOW_BEHAVIOR, WS_TABSTOP_BIT,
};

/// 面板已展示但本体尚未消费的设置键：标题追加「未实现」并禁用，避免用户误以为生效。
const UNIMPLEMENTED: [&str; 5] = [
    "fancyzones_appLastZone_moveWindows",
    "fancyzones_openWindowOnActiveMonitor",
    "fancyzones_flashZonesOnQuickSwitch",
    "fancyzones_disableRoundCornersOnSnap",
    "fancyzones_layoutNameLabelEnabled",
];

impl Form {
    fn add_flag_toggle(
        &mut self,
        group: usize,
        row: usize,
        id: &'static str,
        default: bool,
        index: usize,
    ) -> HWND {
        let label = if UNIMPLEMENTED.contains(&id) {
            format!("{} ({})", i18n::t(id), i18n::t("unimplemented_suffix"))
        } else {
            i18n::t(id).to_string()
        };
        let hwnd = self.add_toggle(group, row, id, &label, default, index);
        if UNIMPLEMENTED.contains(&id) {
            unsafe {
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(hwnd, false);
            }
        }
        hwnd
    }

    pub(super) fn build(&mut self) {
        let inst = hinst();
        let scroll = self.scroll;

        let defs: Vec<(&'static str, i32)> = vec![
            (i18n::t("group_drag"), 42 + DRAG.len() as i32 * 28),
            (
                i18n::t("group_window"),
                42 + WINDOW_BEHAVIOR.len() as i32 * 28,
            ),
            (i18n::t("group_switch"), 42 + SWITCH.len() as i32 * 28),
            (i18n::t("group_appearance"), 250),
            (i18n::t("group_layout"), 294),
            (i18n::t("group_excluded"), 170),
            (i18n::t("group_label_name"), 42 + 7 * 30),
            (i18n::t("group_misc"), 42 + 2 * 30),
            (i18n::t("group_hotkey"), 42 + 30),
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
                let _ = self.add_flag_toggle(group, row, id, *default, toggle_index);
                toggle_index += 1;
            }
        }
        for (row, (id, default)) in APPEARANCE.iter().enumerate() {
            let _ = self.add_flag_toggle(3, row, id, *default, toggle_index);
            toggle_index += 1;
        }
        let _ = self.add_flag_toggle(6, 0, LABEL_TOGGLE.0, LABEL_TOGGLE.1, toggle_index);
        toggle_index += 1;
        let _ = self.add_flag_toggle(7, 0, MISC_TOGGLE.0, MISC_TOGGLE.1, toggle_index);
        self.build_appearance(inst);
        self.build_hotkey_field(inst);
        self.build_extra_rows();
        self.build_layout_pane(inst);
        self.build_excluded(inst);
        self.build_buttons(inst);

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

        self.create_tab_control(inst);
        self.sync_track_label();
        self.setup_tooltips();
    }

    pub(super) fn build_buttons(&mut self, inst: HINSTANCE) {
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
    }
}
