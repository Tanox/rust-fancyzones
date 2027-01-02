//! 设置面板「启动」分组：开机自启开关（自绘开关）。
//! 唯一事实源是 `Startup\rust-fancyzones.lnk`，不往 `settings.json` 写新键，随面板「保存」落盘。

use crate::i18n;
use crate::platform as p;
use crate::shortcut;

use super::metrics::{TOGGLE_H, TOGGLE_STEP};
use super::widgets::hinst;
use super::{toggle, Form, Placement, ID_AUTOSTART_TOGGLE};

impl Form {
    pub(super) fn build_autostart_row(&mut self, group: usize, row: usize) {
        let hwnd = toggle::create(
            self.pane.scroll,
            ID_AUTOSTART_TOGGLE,
            i18n::t("tray_menu_autostart"),
            shortcut::exists(),
            hinst(),
        );
        self.controls.autostart_box = hwnd;
        self.rows.placements.push(Placement {
            hwnd,
            group,
            x: 14,
            y: 20 + row as i32 * TOGGLE_STEP,
            w: 200,
            h: TOGGLE_H,
            stretch: true,
        });
    }

    fn autostart_wanted(&self) -> bool {
        toggle::get(self.controls.autostart_box)
    }

    /// 把开关状态落到快捷方式；失败返回 false（调用方提示但保留已保存的设置）。
    pub(super) fn apply_autostart(&self) -> bool {
        let exe = format!("{}\\rust-fancyzones.exe", p::exe_dir());
        shortcut::apply(self.autostart_wanted(), &exe, &p::exe_dir())
    }
}
