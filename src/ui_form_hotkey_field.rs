//! 设置面板热键输入框（编辑器 / 标签页切换 / 旋转模式）及其提示标签。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::hotkey::HotkeyState;
use super::metrics::ROW_STEP;
use super::widgets::child;
use super::{Form, Placement, ID_HOTKEY, WS_TABSTOP_BIT};

/// 面板热键框：(设置键, 标签词条)。顺序即分组内从上到下的行序。
const HOTKEY_FIELDS: [(&str, &str); 4] = [
    ("fancyzones_editor_hotkey", "label_hotkey"),
    ("fancyzones_nextTab_hotkey", "label_hotkey_next"),
    ("fancyzones_prevTab_hotkey", "label_hotkey_prev"),
    ("fancyzones_monitorRotation_hotkey", "label_hotkey_rotation"),
];

impl Form {
    pub(super) fn build_hotkey_field(&mut self, inst: HINSTANCE) {
        let scroll = self.pane.scroll;
        for (index, (key, label_key)) in HOTKEY_FIELDS.iter().enumerate() {
            let row_y = 16 + index as i32 * ROW_STEP;
            let label = child(
                scroll,
                w!("STATIC"),
                i18n::t(label_key),
                w32::SS_LEFT,
                0,
                0,
                inst,
            );
            p::set_font(label, self.metrics.font);
            self.collections.labels.push((*label_key, label));
            self.rows.placements.push(Placement {
                hwnd: label,
                group: 8,
                x: 14,
                y: row_y + 4,
                w: 92,
                h: 20,
                stretch: false,
            });

            let hotkey = child(
                scroll,
                w!("FZHotkey"),
                "",
                WS_TABSTOP_BIT,
                0,
                ID_HOTKEY + index,
                inst,
            );
            let hotkey_state = Box::new(HotkeyState {
                hotkey: self.data.store.get_hotkey(key),
                capturing: false,
                font: self.metrics.font,
            });
            // SAFETY: `hotkey_state` 刚 `Box::new`，`Box::into_raw` 把所有权交给窗口；
            // 回收由 `FZHotkey` 类的 `WM_DESTROY` 分支 `Box::from_raw` 完成，只回收一次。
            unsafe {
                SetWindowLongPtrW(hotkey, GWLP_USERDATA, Box::into_raw(hotkey_state) as isize)
            };
            self.collections.hotkeys.push((key, hotkey));
            self.rows.placements.push(Placement {
                hwnd: hotkey,
                group: 8,
                x: 108,
                y: row_y,
                w: 202,
                h: 24,
                stretch: false,
            });
        }

        let hint = child(
            scroll,
            w!("STATIC"),
            i18n::t("hint_hotkey"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(hint, self.metrics.font);
        self.collections.labels.push(("hint_hotkey", hint));
        self.rows.placements.push(Placement {
            hwnd: hint,
            group: 8,
            x: 318,
            y: 20,
            w: 190,
            h: 20,
            stretch: false,
        });
    }
}
