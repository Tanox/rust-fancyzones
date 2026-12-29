//! 设置面板「启动」分组：开机自启复选框。
//! 唯一事实源是 `Startup\rust-fancyzones.lnk`，不往 `settings.json` 写新键，随面板「保存」落盘。

use windows::core::w;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::shortcut;
use crate::w32;

use super::metrics::ROW_STEP;
use super::widgets::{child, hinst};
use super::{Form, Placement, ID_AUTOSTART_TOGGLE, WS_TABSTOP_BIT};

impl Form {
    pub(super) fn build_autostart_row(&mut self, group: usize, row: usize) {
        let hwnd = child(
            self.scroll,
            w!("BUTTON"),
            i18n::t("tray_menu_autostart"),
            w32::BS_AUTOCHECKBOX | WS_TABSTOP_BIT,
            0,
            ID_AUTOSTART_TOGGLE,
            hinst(),
        );
        p::set_font(hwnd, self.font);
        w32::send(hwnd, BM_SETCHECK, usize::from(shortcut::exists()), 0);
        self.autostart_box = hwnd;
        self.placements.push(Placement {
            hwnd,
            group,
            x: 14,
            y: 20 + row as i32 * ROW_STEP,
            w: 200,
            h: 22,
            stretch: true,
        });
    }

    fn autostart_wanted(&self) -> bool {
        w32::send(self.autostart_box, BM_GETCHECK, 0, 0) == w32::BST_CHECKED_VALUE
    }

    /// 把复选框状态落到快捷方式；失败返回 false（调用方提示但保留已保存的设置）。
    pub(super) fn apply_autostart(&self) -> bool {
        let exe = format!("{}\\rust-fancyzones.exe", p::exe_dir());
        shortcut::apply(self.autostart_wanted(), &exe, &p::exe_dir())
    }
}
