//! 设置面板「关于」页：版本号、平台与许可信息，以及项目主页/许可证按钮。

use windows::core::w;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::metrics::ROW_STEP;
use super::widgets::{child, hinst};
use super::{Form, Placement, ID_OPEN_HOME, ID_OPEN_LICENSE, WS_TABSTOP_BIT};

const ABOUT_GROUP: usize = 10;
const BUTTON_ROW_Y: i32 = 20 + 4 * ROW_STEP;
const BUTTON_W: i32 = 120;
const BUTTON_H: i32 = 26;

impl Form {
    /// 构建关于分组内容（分组框本身已由 `build` 统一创建并放到最底层）。
    pub(super) fn build_about(&mut self) {
        let inst = hinst();
        let arch = std::env::consts::ARCH;
        let lines = [
            i18n::tf("about_version", &[env!("CARGO_PKG_VERSION")]),
            i18n::t("about_desc").to_string(),
            i18n::tf("about_platform", &[arch]),
            i18n::t("about_license").to_string(),
        ];
        for (row, text) in lines.iter().enumerate() {
            self.add_about_label(row, text, inst);
        }
        self.add_about_button(0, i18n::t("about_home"), ID_OPEN_HOME, inst);
        self.add_about_button(
            BUTTON_W + 10,
            i18n::t("about_notices"),
            ID_OPEN_LICENSE,
            inst,
        );
    }

    fn add_about_label(&mut self, row: usize, text: &str, inst: HINSTANCE) {
        let label = child(self.scroll, w!("STATIC"), text, w32::SS_LEFT, 0, 0, inst);
        p::set_font(label, self.font);
        self.placements.push(Placement {
            hwnd: label,
            group: ABOUT_GROUP,
            x: 14,
            y: 20 + row as i32 * ROW_STEP,
            w: 200,
            h: 22,
            stretch: true,
        });
    }

    fn add_about_button(&mut self, x: i32, label: &str, id: usize, inst: HINSTANCE) {
        let button = child(
            self.scroll,
            w!("BUTTON"),
            label,
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            id,
            inst,
        );
        p::set_font(button, self.font);
        self.placements.push(Placement {
            hwnd: button,
            group: ABOUT_GROUP,
            x: 14 + x,
            y: BUTTON_ROW_Y,
            w: BUTTON_W,
            h: BUTTON_H,
            stretch: false,
        });
    }
}
