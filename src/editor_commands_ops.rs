//! 布局编辑器的新增与删除操作：默认名生成、二次确认与写回后的列表选区刷新。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::data;
use super::ui::Editor;

impl Editor {
    /// 新建布局：先在「新建」按钮弹出网格模板菜单，再按所选模板生成（默认名按当前语言 + 序号避开重名）。
    pub(super) fn add_layout(&mut self) {
        let Some(template) = super::template_menu::choose(self.hwnd, self.btn_new) else {
            return;
        };
        let name = self.next_default_name();
        match data::add_layout_from(template, &name) {
            Ok(layout) => {
                self.reload_layouts(None);
                self.select_uuid(&layout.uuid);
                self.set_status(i18n::t("editor_added"));
            }
            Err(err) => self.set_status(&i18n::tf("editor_add_failed", &[&err])),
        }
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

    fn next_default_name(&self) -> String {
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

    fn select_uuid(&mut self, uuid: &str) {
        let Some(index) = self
            .layouts
            .iter()
            .position(|l| l.uuid.eq_ignore_ascii_case(uuid))
        else {
            return;
        };
        w32::send(self.list, w32::LB_SETCURSEL, index, 0);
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
