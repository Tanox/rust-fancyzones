//! 设置面板「备份与恢复」分组：导出、差异确认恢复、打开备份目录与历史列表。

use std::fs;

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::backup_export;
use crate::i18n;
use crate::platform as p;
use crate::store;
use crate::w32;

use super::widgets::child;
use super::{Form, ID_EXPORT_BACKUP, ID_OPEN_BACKUP_DIR, ID_RESTORE_BACKUP, WS_TABSTOP_BIT};

impl Form {
    fn place(&mut self, hwnd: HWND, x: i32, y: i32, w: i32, h: i32, stretch: bool) {
        p::set_font(hwnd, self.metrics.font);
        self.rows.placements.push(super::Placement {
            hwnd,
            group: 11,
            x,
            y,
            w,
            h,
            stretch,
        });
    }

    pub(super) fn build_backup_group(&mut self, inst: HINSTANCE) {
        let scroll = self.pane.scroll;
        let hint = child(
            scroll,
            w!("STATIC"),
            i18n::t("backup_hint"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        self.place(hint, 14, 20, 590, 18, false);
        self.collections.labels.push(("backup_hint", hint));
        let list = child(
            scroll,
            w!("LISTBOX"),
            "",
            w32::LBS_NOTIFY | WS_TABSTOP_BIT,
            0,
            0,
            inst,
        );
        self.place(list, 14, 42, 590, 84, true);
        self.inputs.backup_list = list;
        for (label, id, x) in [
            ("btn_export_backup", ID_EXPORT_BACKUP, 14),
            ("btn_restore_backup", ID_RESTORE_BACKUP, 156),
            ("btn_open_backup_dir", ID_OPEN_BACKUP_DIR, 298),
        ] {
            let btn = child(
                scroll,
                w!("BUTTON"),
                i18n::t(label),
                w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
                0,
                id,
                inst,
            );
            self.place(btn, x, 130, 134, 26, false);
            self.collections.labels.push((label, btn));
            match id {
                ID_EXPORT_BACKUP => self.controls.btn_export_backup = btn,
                ID_RESTORE_BACKUP => self.controls.btn_restore_backup = btn,
                _ => self.controls.btn_open_backup_dir = btn,
            }
        }
        self.refresh_backup_list();
    }

    pub(super) fn refresh_backup_list(&mut self) {
        self.collections.backup_infos = backup_export::list_backups();
        w32::send(self.inputs.backup_list, w32::LB_RESETCONTENT, 0, 0);
        for info in &self.collections.backup_infos {
            let line = format!(
                "{}  |  {}  |  {}",
                info.name, info.created_at, info.app_version
            );
            let text = p::wide(&line);
            w32::send(
                self.inputs.backup_list,
                w32::LB_ADDSTRING,
                0,
                text.as_ptr() as isize,
            );
        }
    }

    pub(super) fn notice(&self, text: &str, style: MESSAGEBOX_STYLE) {
        let _guard = crate::reentry::ModalGuard::enter();
        p::msg(Some(self.hwnd), text, i18n::t("app_title"), style);
    }

    pub(super) fn export_backup(&mut self) {
        let _guard = crate::reentry::ModalGuard::enter();
        let dir = backup_export::backup_dir();
        let ask = i18n::tf(
            "backup_export_ask",
            &[&dir.to_string_lossy(), &backup_export::managed_files_text()],
        );
        let answer = p::msg(
            Some(self.hwnd),
            &ask,
            i18n::t("backup_confirm_title"),
            MB_YESNOCANCEL | MB_ICONQUESTION,
        );
        let dest = if answer == IDYES {
            backup_export::next_free_path()
        } else if answer == IDNO {
            let Some(path) = super::backup_dialog::pick_path(true, self.hwnd) else {
                self.notice(i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
                return;
            };
            path
        } else {
            self.notice(i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
            return;
        };
        match backup_export::export_to(&store::config_dir(), &dest, env!("CARGO_PKG_VERSION")) {
            Ok(path) => {
                self.refresh_backup_list();
                self.notice(
                    &i18n::tf("backup_export_ok", &[&path.to_string_lossy()]),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            Err(err) => self.notice(
                &i18n::tf("backup_export_failed", &[&err]),
                MB_OK | MB_ICONERROR,
            ),
        }
    }

    pub(super) fn open_backup_dir(&mut self) {
        let dir = backup_export::backup_dir();
        let existed = dir.exists();
        if let Err(err) = fs::create_dir_all(&dir) {
            self.notice(
                &i18n::tf("backup_export_failed", &[&err.to_string()]),
                MB_OK | MB_ICONERROR,
            );
            return;
        }
        if !existed {
            self.notice(
                &i18n::tf("backup_dir_created", &[&dir.to_string_lossy()]),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        let _guard = crate::reentry::ModalGuard::enter();
        p::shell_open(&dir.to_string_lossy(), None);
    }
}
