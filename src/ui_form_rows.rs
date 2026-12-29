//! 设置面板行控件构建：开关复选框、颜色行、整数输入行与滑块标签同步。

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::metrics::ROW_STEP;
use super::swatch::SwatchState;
use super::widgets::{child, hinst, parse_color};
use super::{
    ColorField, Form, IntField, Placement, ID_COLOR_BASE, ID_INT_BASE, ID_SWATCH, ID_TOGGLE_BASE,
    WS_EX_CLIENTEDGE_BIT, WS_TABSTOP_BIT,
};

impl Form {
    pub(super) fn add_toggle(
        &mut self,
        group: usize,
        row: usize,
        id: &'static str,
        label: &str,
        default: bool,
        index: usize,
    ) -> HWND {
        let inst = hinst();
        let hwnd = child(
            self.scroll,
            w!("BUTTON"),
            label,
            w32::BS_AUTOCHECKBOX | WS_TABSTOP_BIT,
            0,
            ID_TOGGLE_BASE + index,
            inst,
        );
        p::set_font(hwnd, self.font);
        let checked = self.store.get_bool(id, default);
        w32::send(hwnd, BM_SETCHECK, if checked { 1 } else { 0 }, 0);
        self.toggles.push((id, hwnd));
        self.placements.push(Placement {
            hwnd,
            group,
            x: 14,
            y: 20 + row as i32 * ROW_STEP,
            w: 200,
            h: 22,
            stretch: true,
        });
        hwnd
    }

    pub(super) fn add_color_row(
        &mut self,
        group: usize,
        y: i32,
        id: &'static str,
        default_hex: &str,
    ) {
        let inst = hinst();
        let label = child(
            self.scroll,
            w!("STATIC"),
            i18n::t(id),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(label, self.font);
        self.placements.push(Placement {
            hwnd: label,
            group,
            x: 14,
            y: y + 2,
            w: 180,
            h: 20,
            stretch: false,
        });
        let color = self.store.get_string(id, default_hex);
        let swatch = child(self.scroll, w!("FZSwatch"), "", 0, 0, ID_SWATCH, inst);
        let swatch_state = Box::new(SwatchState {
            color: parse_color(&color),
        });
        unsafe { SetWindowLongPtrW(swatch, GWLP_USERDATA, Box::into_raw(swatch_state) as isize) };
        self.placements.push(Placement {
            hwnd: swatch,
            group,
            x: 200,
            y,
            w: 28,
            h: 22,
            stretch: false,
        });
        let index = self.colors.len();
        let button = child(
            self.scroll,
            w!("BUTTON"),
            i18n::t("btn_pick_color"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_COLOR_BASE + index,
            inst,
        );
        p::set_font(button, self.font);
        self.placements.push(Placement {
            hwnd: button,
            group,
            x: 236,
            y: y - 2,
            w: 110,
            h: 26,
            stretch: false,
        });
        self.colors.push(ColorField { id, swatch, color });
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
        let inst = hinst();
        let label = child(
            self.scroll,
            w!("STATIC"),
            i18n::t(id),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(label, self.font);
        self.placements.push(Placement {
            hwnd: label,
            group,
            x: 14,
            y: y + 2,
            w: 180,
            h: 20,
            stretch: false,
        });
        let index = self.ints.len();
        let edit = child(
            self.scroll,
            w!("EDIT"),
            "",
            w32::ES_NUMBER | w32::ES_AUTOHSCROLL | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_INT_BASE + index,
            inst,
        );
        p::set_font(edit, self.font);
        let value = self.store.get_int(id, default).clamp(min, max);
        let text = p::wide(&value.to_string());
        unsafe {
            let _ = SetWindowTextW(edit, PCWSTR(text.as_ptr()));
        }
        self.placements.push(Placement {
            hwnd: edit,
            group,
            x: 200,
            y,
            w: 90,
            h: 24,
            stretch: false,
        });
        self.ints.push(IntField {
            id,
            edit,
            default,
            min,
            max,
        });
    }

    pub(super) fn sync_track_label(&self) {
        if self.track.0.is_null() || self.track_value.0.is_null() {
            return;
        }
        let pos = w32::send(self.track, w32::TBM_GETPOS, 0, 0) as i32;
        let text = p::wide(&format!("{pos}%"));
        unsafe {
            let _ = SetWindowTextW(self.track_value, PCWSTR(text.as_ptr()));
        };
    }
}
