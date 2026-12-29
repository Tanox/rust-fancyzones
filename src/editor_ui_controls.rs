//! 编辑器窗口子控件创建、尺寸排布与预览区自绘。

use std::ffi::c_void;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::preview;
use super::{Editor, ID_CLOSE, ID_DELETE, ID_LIST, ID_NAME, ID_NEW, ID_SAVE, ID_SPACING};

/// 注册编辑器窗口类（`editor_proc` 定义在父模块）。
pub(super) fn register(inst: HINSTANCE) -> bool {
    unsafe {
        let class_name = p::wide(crate::role::EDITOR_WINDOW_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(super::editor_proc),
            hInstance: inst,
            hIcon: crate::icon::app_icon(GetSystemMetrics(SM_CXICON)),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIconSm: crate::icon::app_icon(GetSystemMetrics(SM_CXSMICON)),
            ..Default::default()
        };
        RegisterClassExW(&wc) != 0
    }
}

const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const LBS_NOTIFY: u32 = 0x0000_0001;
const ES_AUTOHSCROLL: u32 = 0x0000_0080;
const LIST_STYLE: u32 = LBS_NOTIFY | WS_BORDER | WS_VSCROLL | WS_TABSTOP;
const EDIT_STYLE: u32 = ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP;
const BUTTON_STYLE: u32 = w32::BS_PUSHBUTTON | WS_TABSTOP;

fn place(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

impl Editor {
    pub(super) fn build(&mut self, inst: HINSTANCE) {
        let hwnd = self.hwnd;
        let label = move |text: &str| p::child_window(hwnd, w!("STATIC"), text, 0, 0, 0, inst);
        self.list_label = label(i18n::t("editor_layouts"));
        self.preview_label = label(i18n::t("editor_preview"));
        self.name_label = label(i18n::t("editor_name"));
        self.spacing_label = label(i18n::t("editor_spacing"));
        self.monitor_label = label(&i18n::tf("editor_monitor", &[&self.target.label]));
        self.status = label("");
        self.list = p::child_window(hwnd, w!("LISTBOX"), "", LIST_STYLE, 0, ID_LIST, inst);
        self.name_edit = p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_NAME, inst);
        self.spacing_edit = p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_SPACING, inst);
        self.build_hotkey(inst);
        self.btn_save = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_save"),
            BUTTON_STYLE,
            0,
            ID_SAVE,
            inst,
        );
        self.btn_close = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_close"),
            BUTTON_STYLE,
            0,
            ID_CLOSE,
            inst,
        );
        self.btn_new = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_new"),
            BUTTON_STYLE,
            0,
            ID_NEW,
            inst,
        );
        self.btn_delete = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_delete"),
            BUTTON_STYLE,
            0,
            ID_DELETE,
            inst,
        );
        let controls = [
            self.list_label,
            self.preview_label,
            self.name_label,
            self.spacing_label,
            self.monitor_label,
            self.status,
            self.list,
            self.name_edit,
            self.spacing_edit,
            self.btn_save,
            self.btn_close,
            self.btn_new,
            self.btn_delete,
        ];
        for ctrl in controls {
            p::set_font(ctrl, self.font);
        }
        self.reload_layouts(None);
    }

    pub(super) fn layout(&mut self) {
        let mut client = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut client);
        }
        let s = self.scale;
        let px = |v: f32| (v * s).round() as i32;
        let margin = px(12.0);
        let header_y = px(10.0);
        let label_h = px(18.0);
        let top = px(36.0);
        let bottom = (client.bottom - px(132.0)).max(top + px(80.0));
        let list_w = px(180.0);
        place(self.list_label, margin, header_y, list_w, label_h);
        place(self.list, margin, top, list_w, bottom - top);
        let preview_left = margin + list_w + margin;
        let preview_right = (client.right - margin).max(preview_left + px(80.0));
        self.preview_rect = RECT {
            left: preview_left,
            top,
            right: preview_right,
            bottom,
        };
        place(
            self.preview_label,
            preview_left,
            header_y,
            preview_right - preview_left,
            label_h,
        );

        let y1 = bottom + px(10.0);
        let edit_h = px(24.0);
        let edit_y = y1 + px(20.0);
        let name_w = px(340.0);
        let spacing_x = margin + name_w + px(16.0);
        place(self.name_label, margin, y1, name_w, label_h);
        place(self.name_edit, margin, edit_y, name_w, edit_h);
        place(self.spacing_label, spacing_x, y1, px(98.0), label_h);
        place(self.spacing_edit, spacing_x, edit_y, px(90.0), edit_h);
        self.layout_hotkey(spacing_x + px(102.0), y1, edit_y, edit_h);

        let y2 = edit_y + edit_h + px(10.0);
        let gap = px(8.0);
        let btn_w = px(80.0);
        let btn_h = px(28.0);
        let right = client.right - margin;
        let buttons_w = btn_w * 4 + gap * 3;
        let info_w = (right - buttons_w - margin - gap).max(px(160.0));
        place(self.monitor_label, margin, y2, info_w, label_h);
        place(self.status, margin, y2 + px(22.0), info_w, label_h);
        let mut x = right - btn_w;
        for hwnd in [self.btn_close, self.btn_save, self.btn_delete, self.btn_new] {
            place(hwnd, x, y2, btn_w, btn_h);
            x -= btn_w + gap;
        }
    }

    pub(super) fn paint(&self, hdc: HDC) {
        unsafe {
            let mut client = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut client);
            FillRect(hdc, &client, GetSysColorBrush(COLOR_BTNFACE));
            match self.selected.and_then(|index| self.layouts.get(index)) {
                Some(layout) => {
                    preview::paint(hdc, self.preview_rect, layout, &self.target, &self.style)
                }
                None => {
                    let brush = CreateSolidBrush(preview::BG_COLOR);
                    FillRect(hdc, &self.preview_rect, brush);
                    let _ = DeleteObject(brush.into());
                }
            }
        }
    }
}
