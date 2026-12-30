//! 设置面板「备份与恢复」分组：导出、差异确认恢复、打开备份目录与历史列表。

use std::fs;
use std::path::PathBuf;

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::backup_export;
use crate::backup_restore::{self, DiffKind, RestorePlan};
use crate::i18n;
use crate::platform as p;
use crate::store::{self, Store};
use crate::w32;

use super::widgets::child;
use super::{Form, ID_EXPORT_BACKUP, ID_OPEN_BACKUP_DIR, ID_RESTORE_BACKUP, WS_TABSTOP_BIT};

impl Form {
    fn place(&mut self, hwnd: HWND, x: i32, y: i32, w: i32, h: i32, stretch: bool) {
        p::set_font(hwnd, self.font);
        self.placements.push(super::Placement {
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
        let scroll = self.scroll;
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
        self.backup_list = list;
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
            match id {
                ID_EXPORT_BACKUP => self.btn_export_backup = btn,
                ID_RESTORE_BACKUP => self.btn_restore_backup = btn,
                _ => self.btn_open_backup_dir = btn,
            }
        }
        self.refresh_backup_list();
    }

    pub(super) fn refresh_backup_list(&mut self) {
        self.backup_infos = backup_export::list_backups();
        w32::send(self.backup_list, w32::LB_RESETCONTENT, 0, 0);
        for info in &self.backup_infos {
            let line = format!(
                "{}  |  {}  |  {}",
                info.name, info.created_at, info.app_version
            );
            let text = p::wide(&line);
            w32::send(
                self.backup_list,
                w32::LB_ADDSTRING,
                0,
                text.as_ptr() as isize,
            );
        }
    }

    fn notice(&self, text: &str, style: MESSAGEBOX_STYLE) {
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
                self.notice(&i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
                return;
            };
            path
        } else {
            self.notice(&i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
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

    pub(super) fn restore_backup(&mut self) {
        let _guard = crate::reentry::ModalGuard::enter();
        let selected = w32::send(self.backup_list, w32::LB_GETCURSEL, 0, 0);
        let path: PathBuf = if selected >= 0 {
            let Some(info) = self.backup_infos.get(selected as usize) else {
                self.notice(&i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
                return;
            };
            info.path.clone()
        } else {
            let Some(path) = super::backup_dialog::pick_path(false, self.hwnd) else {
                self.notice(&i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
                return;
            };
            path
        };
        let cfg = store::config_dir();
        let plan = match backup_restore::validate_and_plan(&path, &cfg) {
            Ok(plan) => plan,
            Err(err) => {
                self.notice(&i18n::tf("backup_invalid", &[&err]), MB_OK | MB_ICONERROR);
                return;
            }
        };
        // MB_DEFBUTTON2：默认焦点停在「取消」，防止误覆盖
        let answer = p::msg(
            Some(self.hwnd),
            &confirm_body(&plan),
            i18n::t("backup_confirm_title"),
            MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2,
        );
        if answer != IDOK {
            self.notice(&i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
            return;
        }
        let summary = backup_restore::apply_plan(&plan, &cfg, true);
        self.store = Store::load();
        self.dirty = false;
        let mut text = i18n::tf(
            "backup_result",
            &[
                &summary.applied.to_string(),
                &summary.skipped.to_string(),
                &summary.failed.to_string(),
            ],
        );
        text.push('\n');
        text.push_str(i18n::t("backup_reload_hint"));
        if let Some(err) = &summary.error {
            text.push('\n');
            text.push_str(err);
        }
        let icon = if summary.failed > 0 {
            MB_ICONERROR
        } else {
            MB_ICONINFORMATION
        };
        self.notice(&text, MB_OK | icon);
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

fn confirm_body(plan: &RestorePlan) -> String {
    let lines: Vec<String> = plan
        .diffs
        .iter()
        .map(|d| {
            let tag = match d.kind {
                DiffKind::Add => "backup_item_add",
                DiffKind::Overwrite => "backup_item_overwrite",
                DiffKind::Skip => "backup_item_skip",
            };
            let mut line = format!("{}: {}", i18n::t(tag), d.name);
            if !d.detail.is_empty() {
                line.push_str(" (");
                line.push_str(&i18n::tf("backup_diff_changed", &[&d.detail]));
                line.push(')');
            }
            line
        })
        .collect();
    i18n::tf(
        "backup_confirm_body",
        &[
            &plan.backup.created_at,
            &plan.backup.app_version,
            env!("CARGO_PKG_VERSION"),
            &plan.add_count.to_string(),
            &plan.overwrite_count.to_string(),
            &plan.skip_count.to_string(),
            &lines.join("\n"),
        ],
    )
}
