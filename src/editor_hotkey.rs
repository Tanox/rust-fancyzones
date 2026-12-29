//! 编辑器快速切换热键控件（0–9 数字键）：创建、排布、回显与读取。
//! 保存时的合法性/占用校验与写盘见 `editor_commands.rs`。

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;

use super::Editor;

const ID_HOTKEY: usize = 1008;
/// ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP
const EDIT_STYLE: u32 = 0x0000_0080 | 0x0080_0000 | 0x0001_0000;

impl Editor {
    pub(super) fn build_hotkey(&mut self, inst: HINSTANCE) {
        let hwnd = self.hwnd;
        self.hotkey_label = p::child_window(
            hwnd,
            w!("STATIC"),
            i18n::t("editor_quick_hotkey"),
            0,
            0,
            0,
            inst,
        );
        self.hotkey_edit = p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_HOTKEY, inst);
        p::set_font(self.hotkey_label, self.font);
        p::set_font(self.hotkey_edit, self.font);
    }

    pub(super) fn layout_hotkey(&self, left: i32, y1: i32, edit_y: i32, edit_h: i32) {
        let s = self.scale;
        let px = |v: f32| (v * s).round() as i32;
        let label_h = px(18.0);
        unsafe {
            let _ = SetWindowPos(
                self.hotkey_label,
                None,
                left,
                y1,
                px(130.0),
                label_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.hotkey_edit,
                None,
                left + px(132.0),
                edit_y,
                px(64.0),
                edit_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    /// 回显选中布局的快速热键（未设置时清空输入框）。
    pub(crate) fn show_hotkey(&self, key: Option<i32>) {
        let text = key.map(|k| k.to_string()).unwrap_or_default();
        let wide = p::wide(&text);
        unsafe {
            let _ = SetWindowTextW(self.hotkey_edit, PCWSTR(wide.as_ptr()));
        }
    }

    /// 读取输入框文本（热键数字或空串）。
    pub(crate) fn read_hotkey(&self) -> String {
        let len = unsafe { GetWindowTextLengthW(self.hotkey_edit) };
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = unsafe { GetWindowTextW(self.hotkey_edit, &mut buf) };
        String::from_utf16_lossy(&buf[..copied.max(0) as usize])
    }
}
