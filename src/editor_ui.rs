//! 布局编辑器窗口过程与入口（Win32 原生子控件 + 自绘预览区）。
//! 控件事件与保存写回见 `editor_commands.rs`。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::overlay_render::ZoneStyle;
use crate::fzcore::settings::Settings;
use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::data::EditorLayout;
use super::params::{self, TargetMonitor};
use super::preview;

pub(super) const ID_LIST: usize = 1001;
pub(super) const ID_NAME: usize = 1002;
pub(super) const ID_SPACING: usize = 1003;
pub(super) const ID_SAVE: usize = 1004;
pub(super) const ID_CLOSE: usize = 1005;

const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const LBS_NOTIFY: u32 = 0x0000_0001;
const ES_AUTOHSCROLL: u32 = 0x0000_0080;
const LIST_STYLE: u32 = LBS_NOTIFY | WS_BORDER | WS_VSCROLL | WS_TABSTOP;
const EDIT_STYLE: u32 = ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP;
const BUTTON_STYLE: u32 = w32::BS_PUSHBUTTON | WS_TABSTOP;
const MAIN_STYLE: u32 = 0x00CE_0000 | 0x0200_0000; // WS_OVERLAPPEDWINDOW 去最大化 + WS_CLIPCHILDREN

/// 编辑器窗口状态（由 GWLP_USERDATA 持有）。
pub(crate) struct Editor {
    pub(super) hwnd: HWND,
    pub(super) list: HWND,
    list_label: HWND,
    preview_label: HWND,
    name_label: HWND,
    spacing_label: HWND,
    pub(super) name_edit: HWND,
    pub(super) spacing_edit: HWND,
    pub(super) monitor_label: HWND,
    pub(super) status: HWND,
    pub(super) btn_save: HWND,
    pub(super) btn_close: HWND,
    pub(super) layouts: Vec<EditorLayout>,
    pub(super) selected: Option<usize>,
    pub(super) target: TargetMonitor,
    pub(super) preview_rect: RECT,
    pub(super) scale: f32,
    font: HFONT,
    style: ZoneStyle,
}

fn place(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

impl Editor {
    fn build(&mut self, inst: HINSTANCE) {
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
        self.spacing_edit =
            p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_SPACING, inst);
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
        ];
        for ctrl in controls {
            p::set_font(ctrl, self.font);
        }
        self.reload_layouts(None);
    }

    fn layout(&mut self) {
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
        place(self.spacing_label, spacing_x, y1, px(150.0), label_h);
        place(self.spacing_edit, spacing_x, edit_y, px(90.0), edit_h);

        let y2 = edit_y + edit_h + px(10.0);
        let info_w = (client.right - preview_left - px(196.0)).max(px(160.0));
        place(self.monitor_label, margin, y2, info_w, label_h);
        place(self.status, margin, y2 + px(22.0), info_w, label_h);
        let btn_w = px(80.0);
        let btn_h = px(28.0);
        let right = client.right - margin;
        place(self.btn_close, right - btn_w, y2, btn_w, btn_h);
        place(self.btn_save, right - btn_w * 2 - px(8.0), y2, btn_w, btn_h);
    }

    fn paint(&self, hdc: HDC) {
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

unsafe extern "system" fn editor_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Editor;
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let form = &mut *ptr;
    match msg {
        WM_SIZE => {
            form.layout();
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = (640.0 * form.scale).round() as i32;
            info.ptMinTrackSize.y = (420.0 * form.scale).round() as i32;
            LRESULT(0)
        }
        WM_COMMAND => form.on_command(hwnd, wparam),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            form.paint(hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if !form.font.0.is_null() {
                let _ = DeleteObject(form.font.into());
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn register(inst: HINSTANCE) -> bool {
    unsafe {
        let class_name = p::wide("FancyZonesEditorWnd");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(editor_proc),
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

/// 创建编辑器窗口并运行消息循环，直到窗口关闭。
pub(crate) fn run() -> i32 {
    unsafe {
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return 1;
        };
        let inst = HINSTANCE(module.0);
        if !register(inst) {
            return 1;
        }
        let class_name = p::wide("FancyZonesEditorWnd");
        let title = p::wide(i18n::t("editor_title"));
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            w32::style(MAIN_STYLE),
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            720,
            500,
            None,
            None,
            Some(inst),
            None,
        ) else {
            return 1;
        };
        let dpi = p::dpi_of(hwnd);
        let settings = Settings::load();
        let ed = Box::new(Editor {
            hwnd,
            list: HWND::default(),
            list_label: HWND::default(),
            preview_label: HWND::default(),
            name_label: HWND::default(),
            spacing_label: HWND::default(),
            name_edit: HWND::default(),
            spacing_edit: HWND::default(),
            monitor_label: HWND::default(),
            status: HWND::default(),
            btn_save: HWND::default(),
            btn_close: HWND::default(),
            layouts: Vec::new(),
            selected: None,
            target: params::load_target(),
            preview_rect: RECT::default(),
            scale: dpi as f32 / 96.0,
            font: p::font("Microsoft YaHei UI", 9.0, dpi, false),
            style: preview::style_from(&settings),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ed) as isize);
        let form = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Editor);
        form.build(inst);
        let width = (720.0 * dpi as f32 / 96.0) as i32;
        let height = (500.0 * dpi as f32 / 96.0) as i32;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let _ = SetWindowPos(
            hwnd,
            None,
            (screen_w - width) / 2,
            (screen_h - height) / 2,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        form.layout();
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = UpdateWindow(hwnd);

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0).0;
            if ret == 0 || ret == -1 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    0
}
