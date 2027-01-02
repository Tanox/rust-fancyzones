//! 设置面板应用布局到显示器与双击列表项打开编辑器。

use windows::Win32::UI::WindowsAndMessaging::*;

use crate::applied;
use crate::i18n;
use crate::layouts;
use crate::platform as p;
use crate::w32;

use super::Form;

impl Form {
    pub(super) fn apply_selected_layout(&mut self) {
        let selected = w32::send(
            self.inputs.list,
            w32::LVM_GETNEXTITEM,
            usize::MAX,
            w32::LVNI_SELECTED,
        );
        if selected < 0 {
            let _guard = crate::reentry::ModalGuard::enter();
            p::msg(
                Some(self.hwnd),
                i18n::t("select_layout_first"),
                i18n::t("layout_title"),
                MB_OK | MB_ICONWARNING,
            );
            return;
        }
        let layout = match self.collections.layout_list.get(selected as usize) {
            Some(layout) => layout.clone(),
            None => return,
        };
        let picked = w32::send(self.inputs.monitor_list, w32::CB_GETCURSEL, 0, 0);
        let monitor = if picked >= 0 {
            self.collections.monitors.get(picked as usize).cloned()
        } else {
            None
        };
        let Some(monitor) = monitor else {
            let _guard = crate::reentry::ModalGuard::enter();
            p::msg(
                Some(self.hwnd),
                i18n::t("select_monitor_first"),
                i18n::t("layout_title"),
                MB_OK | MB_ICONWARNING,
            );
            return;
        };

        match applied::apply_layout(&layout, &monitor) {
            Ok(message) => {
                self.collections.layout_list = layouts::list_views();
                self.refresh_layout_rows();
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    Some(self.hwnd),
                    &i18n::tf("apply_hint", &[message.as_str()]),
                    i18n::t("layout_title"),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            Err(err) => {
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    Some(self.hwnd),
                    &i18n::tf("apply_failed", &[&err]),
                    i18n::t("layout_title"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
    }

    pub(super) fn list_double_click(&self) {
        crate::fzcore::editor::launch_editor_with_params();
    }
}
