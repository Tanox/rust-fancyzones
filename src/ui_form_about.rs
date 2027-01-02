//! 设置面板「关于」页：卡片本体由 `ui_about.rs` 自绘，这里只创建卡片左下角的两个原生按钮。

use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND};

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::about;
use super::metrics::{ABOUT_BTN_H, ABOUT_BTN_W, ABOUT_H, ABOUT_PAD};
use super::widgets::{child, hinst};
use super::{Form, Placement, ID_CHECK_UPDATE, ID_OPEN_HOME, ID_OPEN_LICENSE, WS_TABSTOP_BIT};

/// 两个按钮的间距（逻辑像素）。
const BTN_GAP: i32 = 10;

impl Form {
    /// 构建关于页按钮：叠在自绘卡片的左下角（卡片窗口已由 `build` 创建并压到最底层）。
    /// 按钮文案走词条键，创建后登记进 `labels` 以便切语言时原地换字。
    pub(super) fn build_about(&mut self) {
        let inst = hinst();
        let y = ABOUT_H - ABOUT_PAD - ABOUT_BTN_H;
        self.add_about_button(ABOUT_PAD, y, "about_home", ID_OPEN_HOME, inst);
        let x = ABOUT_PAD + ABOUT_BTN_W + BTN_GAP;
        self.add_about_button(x, y, "about_notices", ID_OPEN_LICENSE, inst);
        // 第三枚：「检查更新」从底栏搬到这里（v2.0.128），与版本号同页更符合预期
        let x = x + ABOUT_BTN_W + BTN_GAP;
        let button = self.add_about_button(x, y, "btn_check_update", ID_CHECK_UPDATE, inst);
        self.controls.btn_update = button;
    }

    fn add_about_button(
        &mut self,
        x: i32,
        y: i32,
        key: &'static str,
        id: usize,
        inst: HINSTANCE,
    ) -> HWND {
        let button = child(
            self.pane.scroll,
            w!("BUTTON"),
            i18n::t(key),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            id,
            inst,
        );
        p::set_font(button, self.metrics.font);
        self.collections.labels.push((key, button));
        self.rows.placements.push(Placement {
            hwnd: button,
            group: about::GROUP,
            x,
            y,
            w: ABOUT_BTN_W,
            h: ABOUT_BTN_H,
            stretch: false,
        });
        button
    }
}
