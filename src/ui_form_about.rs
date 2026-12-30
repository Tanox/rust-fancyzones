//! 设置面板「关于」页：卡片本体由 `ui_about.rs` 自绘，这里只创建卡片左下角的两个原生按钮。

use windows::core::w;
use windows::Win32::Foundation::HINSTANCE;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::about;
use super::metrics::{ABOUT_BTN_H, ABOUT_BTN_W, ABOUT_H, ABOUT_PAD};
use super::widgets::{child, hinst};
use super::{Form, Placement, ID_OPEN_HOME, ID_OPEN_LICENSE, WS_TABSTOP_BIT};

/// 两个按钮的间距（逻辑像素）。
const BTN_GAP: i32 = 10;

impl Form {
    /// 构建关于页按钮：叠在自绘卡片的左下角（卡片窗口已由 `build` 创建并压到最底层）。
    pub(super) fn build_about(&mut self) {
        let inst = hinst();
        let y = ABOUT_H - ABOUT_PAD - ABOUT_BTN_H;
        let home = i18n::t("about_home");
        let notices = i18n::t("about_notices");
        self.add_about_button(ABOUT_PAD, y, home, ID_OPEN_HOME, inst);
        let x = ABOUT_PAD + ABOUT_BTN_W + BTN_GAP;
        self.add_about_button(x, y, notices, ID_OPEN_LICENSE, inst);
    }

    fn add_about_button(&mut self, x: i32, y: i32, label: &str, id: usize, inst: HINSTANCE) {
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
            group: about::GROUP,
            x,
            y,
            w: ABOUT_BTN_W,
            h: ABOUT_BTN_H,
            stretch: false,
        });
    }
}
