//! 编辑器窗口创建与消息循环（`editor_ui.rs` 的子模块，可访问 `Editor` 私有字段）。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::UpdateWindow;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::settings::Settings;
use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::super::{backbuffer::BackBuffer, params, preview};
use super::{controls, Editor, MAIN_STYLE};

/// 创建编辑器窗口并运行消息循环，直到窗口关闭。
pub(super) fn run() -> i32 {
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
            btn_defaults: HWND::default(),
            hotkey_value: None,
            hotkey_syncing: false,
            layouts: Vec::new(),
            selected: None,
            target: params::load_target(),
            preview_rect: RECT::default(),
            scale: crate::draw_util::dpi_scale(dpi),
            font: p::font(crate::draw_util::FONT_FACE, 9.0, dpi, false),
            style: preview::style_from(&settings),
            buffer: BackBuffer::new(),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ed) as isize);
        let form = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Editor);
        form.build(inst);
        let width = crate::draw_util::scaled(dpi, 720);
        let height = crate::draw_util::scaled(dpi, 500);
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
