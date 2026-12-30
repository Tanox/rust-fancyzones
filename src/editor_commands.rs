//! 布局编辑器控件事件：列表选中、列表刷新与状态提示；
//! 保存写回见 `editor_commands_save.rs`，新增/删除/默认布局的按钮动作见 `editor_commands_ops.rs`。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::data;
use super::ui::{Editor, ID_CLOSE, ID_DEFAULTS, ID_DELETE, ID_HOTKEY, ID_LIST, ID_NEW, ID_SAVE};

const LBN_SELCHANGE: u32 = 1;
const LB_RESETCONTENT: u32 = 0x0184;
const EN_CHANGE: u32 = 0x0300;

fn layout_text(layout: &data::EditorLayout, defaults: &(Option<String>, Option<String>)) -> String {
    let kind = if layout.kind == "grid" {
        i18n::t("editor_kind_grid")
    } else {
        i18n::t("editor_kind_canvas")
    };
    let mut text = format!("{}  [{kind}]", layout.name);
    for (uuid, key) in [
        (&defaults.0, "editor_default_tag_h"),
        (&defaults.1, "editor_default_tag_v"),
    ] {
        if uuid
            .as_deref()
            .is_some_and(|u| u.eq_ignore_ascii_case(&layout.uuid))
        {
            text.push_str(&format!("  [{}]", i18n::t(key)));
        }
    }
    text
}

impl Editor {
    pub(super) fn set_text(&self, hwnd: HWND, text: &str) {
        let wide = p::wide(text);
        unsafe {
            let _ = SetWindowTextW(hwnd, PCWSTR(wide.as_ptr()));
        }
    }

    pub(super) fn set_status(&self, text: &str) {
        self.set_text(self.status, text);
    }

    pub(super) fn on_command(&mut self, hwnd: HWND, wparam: WPARAM) -> LRESULT {
        let id = wparam.0 & 0xFFFF;
        let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
        if id == ID_LIST && code == LBN_SELCHANGE {
            let sel = w32::send(self.list, w32::LB_GETCURSEL, 0, 0);
            if sel >= 0 {
                self.select_index(sel as usize);
            }
        } else if id == ID_NEW && code == w32::BN_CLICKED {
            self.add_layout();
        } else if id == ID_DELETE && code == w32::BN_CLICKED {
            self.delete_layout();
        } else if id == ID_DEFAULTS && code == w32::BN_CLICKED {
            self.defaults_menu();
        } else if id == ID_SAVE && code == w32::BN_CLICKED {
            self.save();
        } else if id == ID_HOTKEY && code == EN_CHANGE {
            self.on_hotkey_change();
        } else if id == ID_CLOSE && code == w32::BN_CLICKED {
            let _ = unsafe { SendMessageW(hwnd, WM_CLOSE, Some(WPARAM(0)), Some(LPARAM(0))) };
        }
        LRESULT(0)
    }

    /// 从配置重新读入布局并刷新列表；`keep` 为希望保持选中的下标。
    pub(super) fn reload_layouts(&mut self, keep: Option<usize>) {
        match data::load_layouts() {
            Ok(list) => self.layouts = list,
            Err(err) => {
                self.layouts.clear();
                self.selected = None;
                self.clear_fields();
                w32::send(self.list, LB_RESETCONTENT, 0, 0);
                self.set_status(&i18n::tf("editor_save_failed", &[&err]));
                w32::invalidate(self.hwnd);
                return;
            }
        }
        w32::send(self.list, LB_RESETCONTENT, 0, 0);
        let defaults = data::default_uuids();
        for layout in &self.layouts {
            let wide = p::wide(&layout_text(layout, &defaults));
            w32::send(self.list, w32::LB_ADDSTRING, 0, wide.as_ptr() as isize);
        }
        if self.layouts.is_empty() {
            self.selected = None;
            self.clear_fields();
            self.set_status(i18n::t("editor_no_layouts"));
            w32::invalidate(self.hwnd);
            return;
        }
        let index = keep.unwrap_or(0).min(self.layouts.len() - 1);
        w32::send(self.list, w32::LB_SETCURSEL, index, 0);
        self.select_index(index);
    }

    fn clear_fields(&mut self) {
        self.set_text(self.name_edit, "");
        self.set_text(self.spacing_edit, "");
        self.show_hotkey(None);
        unsafe {
            let _ = EnableWindow(self.spacing_edit, false);
            let _ = EnableWindow(self.btn_delete, false);
            let _ = EnableWindow(self.btn_defaults, false);
        }
    }

    pub(super) fn select_index(&mut self, index: usize) {
        let Some(layout) = self.layouts.get(index).cloned() else {
            return;
        };
        self.selected = Some(index);
        self.set_text(self.name_edit, &layout.name);
        self.set_text(self.spacing_edit, &layout.spacing.to_string());
        let key = crate::layout_hotkeys::map()
            .get(&layout.uuid.to_ascii_lowercase())
            .copied();
        self.show_hotkey(key);
        unsafe {
            let _ = EnableWindow(self.spacing_edit, layout.kind == "grid");
            let _ = EnableWindow(self.btn_delete, true);
            let _ = EnableWindow(self.btn_defaults, true);
        }
        if layout.kind == "grid" && layout.grid.is_some() {
            self.set_status(i18n::t("editor_grid_hint"));
        } else if layout.kind == "canvas" && layout.canvas.is_some() {
            self.set_status(i18n::t("editor_canvas_hint"));
        } else {
            self.set_status("");
        }
        w32::invalidate(self.hwnd);
    }
}
