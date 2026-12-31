//! 布局编辑器控件事件：卡片命令分派、选中与状态提示；
//! 卡片重建见 `editor_cards_sync.rs`，保存写回见 `editor_commands_save.rs`，
//! 新增/删除/默认布局的按钮动作见 `editor_commands_ops.rs`。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::cards_api;
use super::cards_sync::template_count;
use super::ui::{Editor, ID_CARDS, ID_CLOSE, ID_DEFAULTS, ID_DELETE, ID_HOTKEY, ID_NEW, ID_SAVE};

const EN_CHANGE: u32 = 0x0300;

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
        if id == ID_CARDS {
            self.on_cards_command(code);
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

    /// 清空右侧表单并把卡片选中一起清掉（无布局 / 读盘失败时用）。
    pub(super) fn clear_fields(&mut self) {
        self.set_text(self.name_edit, "");
        self.set_text(self.spacing_edit, "");
        self.show_hotkey(None);
        cards_api::set_selected(self.cards, None);
        unsafe {
            let _ = EnableWindow(self.spacing_edit, false);
            let _ = EnableWindow(self.btn_delete, false);
            let _ = EnableWindow(self.btn_defaults, false);
        }
    }

    /// 选中布局：刷新表单与预览，并把卡片选中同步到 `模板数 + index`。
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
        cards_api::set_selected(self.cards, Some(template_count() + index));
        cards_api::set_cursor(self.cards, Some(template_count() + index));
        if layout.kind == "grid" && layout.grid.is_some() {
            self.set_status(i18n::t("editor_grid_hint"));
        } else if layout.kind == "canvas" && layout.canvas.is_some() {
            self.set_status(i18n::t("editor_canvas_hint"));
        } else {
            self.set_status("");
        }
        self.redraw_preview();
    }
}
