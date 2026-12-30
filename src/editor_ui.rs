//! 布局编辑器窗口过程与入口（Win32 原生子控件 + 自绘预览区）。
//! 控件创建与排布见 `editor_ui_controls.rs`，控件事件与保存写回见 `editor_commands.rs`。

#[path = "editor_ui_controls.rs"]
mod controls;
#[path = "editor_hotkey.rs"]
mod hotkey;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::{overlay_render::ZoneStyle, settings::Settings};
use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::{
    data::EditorLayout,
    params::{self, TargetMonitor},
    preview,
};

pub(super) const ID_LIST: usize = 1001;
pub(super) const ID_NAME: usize = 1002;
pub(super) const ID_SPACING: usize = 1003;
pub(super) const ID_SAVE: usize = 1004;
pub(super) const ID_CLOSE: usize = 1005;
pub(super) const ID_NEW: usize = 1006;
pub(super) const ID_DELETE: usize = 1007;

const MAIN_STYLE: u32 = 0x00CE_0000 | 0x0200_0000; // WS_OVERLAPPEDWINDOW 去最大化 + WS_CLIPCHILDREN

/// 编辑器窗口状态（由 GWLP_USERDATA 持有）。
pub(crate) struct Editor {
    pub(super) hwnd: HWND,
    pub(super) list: HWND,
    list_label: HWND,
    preview_label: HWND,
    name_label: HWND,
    spacing_label: HWND,
    hotkey_label: HWND,
    pub(super) name_edit: HWND,
    pub(super) spacing_edit: HWND,
    pub(super) hotkey_edit: HWND,
    pub(super) monitor_label: HWND,
    pub(super) status: HWND,
    pub(super) btn_save: HWND,
    pub(super) btn_close: HWND,
    pub(super) btn_new: HWND,
    pub(super) btn_delete: HWND,
    pub(super) layouts: Vec<EditorLayout>,
    pub(super) selected: Option<usize>,
    pub(super) target: TargetMonitor,
    pub(super) preview_rect: RECT,
    pub(super) scale: f32,
    font: HFONT,
    pub(super) style: ZoneStyle,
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
        m if super::grid_ui::is_pointer_message(m) => form.on_grid_mouse(m, lparam),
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

/// 创建编辑器窗口并运行消息循环，直到窗口关闭。
pub(crate) fn run() -> i32 {
    unsafe {
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return 1;
        };
        let inst = HINSTANCE(module.0);
        if !controls::register(inst) {
            return 1;
        }
        let class_name = p::wide(crate::role::EDITOR_WINDOW_CLASS);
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
            hotkey_label: HWND::default(),
            name_edit: HWND::default(),
            spacing_edit: HWND::default(),
            hotkey_edit: HWND::default(),
            monitor_label: HWND::default(),
            status: HWND::default(),
            btn_save: HWND::default(),
            btn_close: HWND::default(),
            btn_new: HWND::default(),
            btn_delete: HWND::default(),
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
