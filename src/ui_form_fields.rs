//! 设置面板字段行构建：颜色行（标签 + 色块 + 取色按钮）与整数输入行（从 `ui_form_rows.rs` 拆出）。

use windows::core::{w, PCWSTR};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::swatch::SwatchState;
use super::widgets::{child, hinst, parse_color};
use super::{
    ColorField, Form, IntField, Placement, ID_COLOR_BASE, ID_INT_BASE, ID_SWATCH,
    WS_EX_CLIENTEDGE_BIT, WS_TABSTOP_BIT,
};

impl Form {
    pub(super) fn add_color_row(
        &mut self,
        group: usize,
        y: i32,
        id: &'static str,
        default_hex: &str,
    ) {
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
        self.collections.labels.push((id, label));
        self.rows.placements.push(Placement {
            hwnd: label,
            group,
            x: 14,
            y: y + 4,
            w: 170,
            h: 20,
            stretch: false,
        });
        let color = self.data.store.get_string(id, default_hex);
        let swatch = child(self.pane.scroll, w!("FZSwatch"), "", 0, 0, ID_SWATCH, inst);
        let swatch_state = Box::new(SwatchState {
            color: parse_color(&color),
        });
        // SAFETY: 刚 `Box::new` 的状态用 `into_raw` 交给色块窗口，`FZSwatch` 的
        // `WM_DESTROY` 里 `Box::from_raw` 回收一次。
        unsafe { SetWindowLongPtrW(swatch, GWLP_USERDATA, Box::into_raw(swatch_state) as isize) };
        self.rows.placements.push(Placement {
            hwnd: swatch,
            group,
            x: 190,
            y,
            w: 30,
            h: 24,
            stretch: false,
        });
        let index = self.collections.colors.len();
        let button = child(
            self.pane.scroll,
            w!("BUTTON"),
            i18n::t("btn_pick_color"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_COLOR_BASE + index,
            inst,
        );
        p::set_font(button, self.metrics.font);
        self.collections.labels.push(("btn_pick_color", button));
        self.rows.placements.push(Placement {
            hwnd: button,
            group,
            x: 226,
            y: y - 1,
            w: 96,
            h: 26,
            stretch: false,
        });
        self.collections
            .colors
            .push(ColorField { id, swatch, color });
    }

    pub(super) fn add_int_row(
        &mut self,
        group: usize,
        y: i32,
        id: &'static str,
        default: i32,
        min: i32,
        max: i32,
    ) {
        self.add_int_row_at(group, 14, y, id, default, (min, max));
    }

    /// 整数行的可定位版本：`x` 为标签左边界，编辑框固定在其右 176px 处（同一行可并排两列）。
    pub(super) fn add_int_row_at(
        &mut self,
        group: usize,
        x: i32,
        y: i32,
        id: &'static str,
        default: i32,
        bounds: (i32, i32),
    ) {
        let (min, max) = bounds;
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
        self.collections.labels.push((id, label));
        self.rows.placements.push(Placement {
            hwnd: label,
            group,
            x,
            y: y + 4,
            w: 170,
            h: 20,
            stretch: false,
        });
        let index = self.collections.ints.len();
        let edit = child(
            self.pane.scroll,
            w!("EDIT"),
            "",
            w32::ES_NUMBER | w32::ES_AUTOHSCROLL | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_INT_BASE + index,
            inst,
        );
        p::set_font(edit, self.metrics.font);
        let value = self.data.store.get_int(id, default).clamp(min, max);
        let text = p::wide(&value.to_string());
        // SAFETY: `text` 是本栈帧宽串，活到调用返回；`SetWindowTextW` 拷贝内容、不持有指针。
        unsafe {
            let _ = SetWindowTextW(edit, PCWSTR(text.as_ptr()));
        }
        self.rows.placements.push(Placement {
            hwnd: edit,
            group,
            x: x + 176,
            y,
            w: 80,
            h: 24,
            stretch: false,
        });
        self.collections.ints.push(IntField {
            id,
            edit,
            default,
            min,
            max,
        });
    }
}
