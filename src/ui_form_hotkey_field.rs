//! 设置面板热键输入框及其提示标签。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::hotkey::HotkeyState;
use super::widgets::child;
use super::{Form, Placement, ID_HOTKEY, WS_TABSTOP_BIT};

impl Form {
    pub(super) fn build_hotkey_field(&mut self, inst: HINSTANCE) {
        let scroll = self.scroll;

        let hotkey_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_hotkey"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(hotkey_label, self.font);
        self.placements.push(Placement {
            hwnd: hotkey_label,
            group: 3,
            x: 14,
            y: 160,
            w: 84,
            h: 20,
            stretch: false,
        });

        let hotkey = child(
            scroll,
            w!("FZHotkey"),
            "",
            WS_TABSTOP_BIT,
            0,
            ID_HOTKEY,
            inst,
        );
        let hotkey_state = Box::new(HotkeyState {
            hotkey: self.store.get_hotkey("fancyzones_editor_hotkey"),
            capturing: false,
            font: self.font,
        });
        unsafe { SetWindowLongPtrW(hotkey, GWLP_USERDATA, Box::into_raw(hotkey_state) as isize) };
        self.hotkey_box = hotkey;
        self.placements.push(Placement {
            hwnd: hotkey,
            group: 3,
            x: 100,
            y: 156,
            w: 210,
            h: 24,
            stretch: false,
        });

        let hint = child(
            scroll,
            w!("STATIC"),
            i18n::t("hint_hotkey"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(hint, self.font);
        self.placements.push(Placement {
            hwnd: hint,
            group: 3,
            x: 318,
            y: 160,
            w: 190,
            h: 20,
            stretch: false,
        });
    }
}
