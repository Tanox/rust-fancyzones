//! 窗口类注册：设置面板、滚动容器、热键框、色块与关于页卡片五个窗口类。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;

use super::about::about_proc;
use super::form_window::form_proc;
use super::hotkey::hotkey_proc;
use super::scroll::scroll_proc;
use super::swatch::swatch_proc;
use super::theme;

pub(super) fn register_classes(inst: HINSTANCE) {
    // SAFETY: 两个 `WNDCLASSEXW` / `WNDCLASSW` 都在本栈帧构造，`lpszClassName` 指向本栈帧宽串，
    // 静态共享的 `IDC_ARROW` 光标由系统持有；`RegisterClass*` 只读结构体、不接管所有权。
    unsafe {
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        // 设置面板挂 exe 内嵌图标（标题栏 / Alt+Tab / 任务栏）
        let class_name = p::wide("rust-fancyzones-settings-wnd");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(form_proc),
            hInstance: inst,
            hIcon: crate::icon::app_icon(GetSystemMetrics(SM_CXICON)),
            hCursor: cursor,
            // 底色用主题画刷（暗色主题下不再是系统 COLOR_BTNFACE）
            hbrBackground: theme::background_brush(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIconSm: crate::icon::app_icon(GetSystemMetrics(SM_CXSMICON)),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let classes: [(&str, WNDPROC); 4] = [
            ("FZScroll", Some(scroll_proc)),
            ("FZHotkey", Some(hotkey_proc)),
            ("FZSwatch", Some(swatch_proc)),
            ("FZAbout", Some(about_proc)),
        ];
        for (name, proc) in classes {
            let class_name = p::wide(name);
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
                lpfnWndProc: proc,
                hInstance: inst,
                hCursor: cursor,
                // 底色用主题画刷（暗色主题下不再是系统 COLOR_BTNFACE）
                hbrBackground: theme::background_brush(),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc);
        }
    }
}
