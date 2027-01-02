//! 设置面板恢复流程：选文件、校验、差异二次确认（默认取消）与执行结果提示。

use std::path::PathBuf;

use windows::Win32::UI::WindowsAndMessaging::*;

use crate::backup_export;
use crate::backup_restore::{self, DiffKind, RestorePlan};
use crate::i18n;
use crate::platform as p;
use crate::store;
use crate::w32;

use super::{backup_dialog, Form};

impl Form {
    pub(super) fn restore_backup(&mut self) {
        let _guard = crate::reentry::ModalGuard::enter();
        let selected = w32::send(self.inputs.backup_list, w32::LB_GETCURSEL, 0, 0);
        let path: PathBuf = if selected >= 0 {
            let Some(info) = self.collections.backup_infos.get(selected as usize) else {
                self.notice(i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
                return;
            };
            info.path.clone()
        } else {
            let Some(path) = backup_dialog::pick_path(false, self.hwnd) else {
                self.notice(i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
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
            self.notice(i18n::t("backup_cancel"), MB_OK | MB_ICONINFORMATION);
            return;
        }
        let summary = backup_restore::apply_plan(&plan, &cfg, true);
        // 成功与部分成功后都回显磁盘配置，避免后续「保存」把旧控件值写回
        self.reload_from_store();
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
    let mut body = i18n::tf(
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
    );
    if backup_export::is_newer_version(&plan.backup.app_version, env!("CARGO_PKG_VERSION")) {
        body.push('\n');
        body.push_str(i18n::t("backup_newer_merge_note"));
    }
    body
}
