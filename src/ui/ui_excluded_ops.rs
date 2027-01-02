//! 排除应用列表的「添加 / 删除」动作：选 exe → 取文件名入列；删除选中项。

use crate::w32;

use super::excluded_pick::pick_exe;
use super::Form;

impl Form {
    /// 添加一个 exe：只存文件名（上游同样按进程名匹配），重名不再加。
    pub(super) fn add_excluded_app(&mut self) {
        if self.inputs.excluded.0.is_null() {
            return;
        }
        let Some(path) = pick_exe(self.hwnd) else {
            return;
        };
        let Some(name) = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .filter(|name| !name.is_empty())
        else {
            return;
        };
        let mut entries = self.excluded_entries();
        if entries.iter().any(|item| item.eq_ignore_ascii_case(&name)) {
            return;
        }
        entries.push(name);
        self.data
            .store
            .set_string("fancyzones_excluded_apps", &entries.join("\r"));
        self.fill_excluded();
        self.data.dirty = true;
    }

    /// 删除选中行；没选中就什么都不做。
    pub(super) fn remove_selected_excluded(&mut self) {
        if self.inputs.excluded.0.is_null() {
            return;
        }
        let selected = w32::send(
            self.inputs.excluded,
            w32::LVM_GETNEXTITEM,
            usize::MAX,
            w32::LVNI_SELECTED,
        );
        if selected < 0 {
            return;
        }
        w32::send(
            self.inputs.excluded,
            w32::LVM_DELETEITEM,
            selected as usize,
            0,
        );
        self.save_excluded();
        self.data.dirty = true;
    }
}
