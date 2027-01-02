//! 设置面板的字体随 DPI 重建（`restyle`）：改 DPI 后把新旧字体换掉并释放旧句柄。
//! 从 `ui_form_save.rs` 拆出，避免该文件顶到 G1 的 200 行。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::DeleteObject;

use crate::draw_util::{FONT_FACE, MONO_FONT_FACE};
use crate::platform as p;

use super::hotkey::hotkey_state;
use super::Form;

impl Form {
    pub(super) fn restyle(&mut self) {
        let (old_font, old_mono) = (self.metrics.font, self.metrics.mono);
        let dpi = self.metrics.dpi;
        self.metrics.font = p::font(FONT_FACE, 9.0, dpi, false);
        self.metrics.mono = p::font(MONO_FONT_FACE, 9.0, dpi, false);

        let placements = &self.rows.placements;
        let mut targets: Vec<(HWND, bool)> = Vec::with_capacity(placements.len() + 9);
        targets.extend(
            placements
                .iter()
                .map(|p| (p.hwnd, p.hwnd == self.inputs.edit)),
        );
        targets.extend(self.rows.groups.iter().map(|h| (*h, false)));
        targets.extend([
            (self.controls.btn_save, false),
            (self.controls.btn_close, false),
            (self.controls.btn_open, false),
            (self.controls.btn_update, false),
            (self.controls.btn_export_backup, false),
            (self.controls.btn_restore_backup, false),
            (self.controls.btn_open_backup_dir, false),
            (self.pane.tab, false),
        ]);
        for (hwnd, mono) in targets {
            let font = if mono {
                self.metrics.mono
            } else {
                self.metrics.font
            };
            p::set_font(hwnd, font);
        }

        for (_, hwnd) in &self.collections.hotkeys {
            hotkey_state(*hwnd).font = self.metrics.font;
        }

        // 关于页卡片是自绘的，字体与图标要跟着 DPI 重建
        if let Some(card) = self.rows.groups.get(super::about::GROUP) {
            super::about::restyle(*card, self.metrics.dpi);
        }

        // SAFETY: 两个旧字体句柄是先前换下、已不挂在任何控件上的 GDI 对象，各释放一次。
        unsafe {
            let _ = DeleteObject(old_font.into());
            let _ = DeleteObject(old_mono.into());
        }
    }
}
