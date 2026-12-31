//! 布局编辑器的新增与删除操作：默认名生成、二次确认与写回后的列表选区刷新。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::data;
use super::default_menu::Action;
use super::ui::Editor;

impl Editor {
    /// 底部「新建」按钮：等价于单击第一张模板卡（`editor_cards_sync.rs::add_layout_from_template`）。
    pub(super) fn add_layout(&mut self) {
        self.add_layout_from_template(0);
    }

    /// 删除当前选中的布局（先弹窗确认），成功后选中相邻项。
    pub(super) fn delete_layout(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(layout) = self.layouts.get(index).cloned() else {
            return;
        };
        let text = i18n::tf("editor_delete_confirm", &[&layout.name]);
        if !confirm(self.hwnd, &text) {
            return;
        }
        match data::delete_layout(&layout.uuid) {
            Ok(()) => {
                let keep = if index + 1 < self.layouts.len() {
                    Some(index)
                } else if index > 0 {
                    Some(index - 1)
                } else {
                    None
                };
                self.reload_layouts(keep);
                self.set_status(i18n::t("editor_deleted"));
            }
            Err(err) => self.set_status(&i18n::tf("editor_delete_failed", &[&err])),
        }
    }

    /// 「默认」按钮：把选中布局设为水平/垂直默认或恢复内置默认，写回后刷新列表标记。
    pub(super) fn defaults_menu(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(layout) = self.layouts.get(index).cloned() else {
            return;
        };
        let Some(action) = super::default_menu::choose(self.hwnd, self.btn_defaults) else {
            return;
        };
        let (vertical, set) = match action {
            Action::Set { vertical } => (vertical, true),
            Action::Reset { vertical } => (vertical, false),
        };
        let orient = i18n::t(if vertical {
            "editor_default_vertical"
        } else {
            "editor_default_horizontal"
        });
        let outcome = if set {
            data::set_default(&layout.uuid, vertical)
                .map(|()| i18n::tf("editor_default_set", &[&layout.name, orient]))
        } else {
            data::reset_default(vertical).map(|()| i18n::tf("editor_default_reset", &[orient]))
        };
        match outcome {
            Ok(message) => {
                self.reload_layouts(Some(index));
                self.set_status(&message);
            }
            Err(err) => self.set_status(&i18n::tf("editor_save_failed", &[&err])),
        }
    }

    pub(super) fn next_default_name(&self) -> String {
        let base = i18n::t("editor_new_name");
        let mut n = 1;
        loop {
            let candidate = format!("{base} {n}");
            if !self
                .layouts
                .iter()
                .any(|l| l.name.eq_ignore_ascii_case(&candidate))
            {
                return candidate;
            }
            n += 1;
        }
    }

    pub(super) fn select_uuid(&mut self, uuid: &str) {
        let Some(index) = self
            .layouts
            .iter()
            .position(|l| l.uuid.eq_ignore_ascii_case(uuid))
        else {
            return;
        };
        self.select_index(index);
    }
}

/// 模态确认框（默认按钮为「否」）；进入模态前置位防止窗口过程重入。
fn confirm(owner: HWND, text: &str) -> bool {
    let answer = {
        let _guard = crate::reentry::ModalGuard::enter();
        p::msg(
            Some(owner),
            text,
            i18n::t("editor_title"),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        )
    };
    answer == IDYES
}
