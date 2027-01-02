//! 设置面板行控件构建：自绘开关行与枚举下拉行、滑块标签同步。
//! 颜色行与整数行见 `ui_form_fields.rs`（按职责拆出，守单文件行数）。

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::combo;
use super::metrics::{TOGGLE_H, TOGGLE_STEP};
use super::toggle;
use super::widgets::{child, hinst};
use super::{Form, Placement, ID_COMBO_BASE, ID_TOGGLE_BASE, WS_TABSTOP_BIT, WS_VSCROLL_BIT};

/// 下拉框创建高度（逻辑像素）：给足展开列表高度，压成一行高会让下拉只剩一项可见。
const COMBO_DROP_H: i32 = 200;

impl Form {
    /// 开关行：`BS_OWNERDRAW` 自绘开关（标题 + 行内说明由 `ui_toggle` 画）。
    pub(super) fn add_toggle(
        &mut self,
        group: usize,
        row: usize,
        id: &'static str,
        default: bool,
        index: usize,
    ) -> HWND {
        let hwnd = toggle::create(
            self.pane.scroll,
            ID_TOGGLE_BASE + index,
            i18n::t(id),
            self.data.store.get_bool(id, default),
            hinst(),
        );
        self.collections.toggles.push((id, hwnd));
        self.rows.placements.push(Placement {
            hwnd,
            group,
            x: 14,
            y: 20 + row as i32 * TOGGLE_STEP,
            w: 200,
            h: TOGGLE_H,
            stretch: true,
        });
        hwnd
    }

    /// 枚举行：标签 + 下拉框（`CBS_DROPDOWNLIST`），选中项按已存值归一化。
    pub(super) fn add_combo_row(&mut self, group: usize, y: i32, id: &'static str) {
        let inst = hinst();
        let label = child(
            self.pane.scroll,
            w!("STATIC"),
            i18n::t(id),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(label, self.metrics.font);
        // 枚举行的标签走文案注册表，切语言时原地换字
        self.collections.labels.push((id, label));
        self.rows.placements.push(Placement {
            hwnd: label,
            group,
            x: 14,
            y: y + 4,
            w: 176,
            h: 20,
            stretch: false,
        });
        let opts = combo::options_for(id).unwrap_or(&[]);
        let default = combo::default_for(id).unwrap_or(0);
        let index = self.collections.combos.len();
        let hwnd = child(
            self.pane.scroll,
            w!("COMBOBOX"),
            "",
            w32::CBS_DROPDOWNLIST | WS_VSCROLL_BIT | WS_TABSTOP_BIT,
            0,
            ID_COMBO_BASE + index,
            inst,
        );
        p::set_font(hwnd, self.metrics.font);
        let value = self.data.store.get_int(id, default);
        combo::fill(hwnd, opts, combo::index_of(opts, value, default));
        self.rows.placements.push(Placement {
            hwnd,
            group,
            x: 196,
            y,
            w: 300,
            h: COMBO_DROP_H,
            stretch: false,
        });
        self.collections.combos.push((id, hwnd));
    }

    pub(super) fn sync_track_label(&self) {
        if self.inputs.track.0.is_null() || self.inputs.track_value.0.is_null() {
            return;
        }
        let pos = w32::send(self.inputs.track, w32::TBM_GETPOS, 0, 0) as i32;
        let text = p::wide(&format!("{pos}%"));
        // SAFETY: `text` 是本栈帧宽串；`self.inputs.track_value` 是本窗体持有的子控件句柄，
        // 拷贝内容、不持有指针。
        unsafe {
            let _ = SetWindowTextW(self.inputs.track_value, PCWSTR(text.as_ptr()));
        };
    }
}
