//! 更新进度窗口（Win32：状态文字 + 进度条 + 取消按钮，定时轮询共享状态）。

use std::ffi::c_void;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::update_ui::{ApplyShared, WM_UPDATE_APPLIED};
use crate::w32;

const TIMER_POLL: usize = 1;
const ID_STATUS: usize = 1;
const ID_BAR: usize = 2;
const ID_CANCEL: usize = 3;
const WS_TABSTOP_BIT: u32 = crate::w32::WS_TABSTOP;
const PBM_SETRANGE32: u32 = 0x0406;

struct ProgressWnd {
    host: HWND,
    shared: Arc<ApplyShared>,
    font: HFONT,
    label: HWND,
    bar: HWND,
    cancel: HWND,
    cancel_requested: bool,
}

#[path = "update_progress_ui.rs"]
mod progress_ui;
use progress_ui::{child, refresh, request_cancel};

/// # Safety
///
/// 窗口过程：只由系统在进度窗口的消息循环里调用；共享状态由 `Arc<ApplyShared>`
/// 持有，`GWLP_USERDATA` 里只放窗口自己的状态。
unsafe extern "system" fn progress_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ProgressWnd;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;
    match msg {
        WM_TIMER if wparam.0 == TIMER_POLL => {
            if state.shared.done.load(Ordering::SeqCst) {
                let _ = DestroyWindow(hwnd);
            } else {
                refresh(state);
            }
            LRESULT(0)
        }
        WM_COMMAND if (wparam.0 & 0xFFFF) == ID_CANCEL => {
            request_cancel(state);
            LRESULT(0)
        }
        WM_CLOSE => {
            if state.shared.done.load(Ordering::SeqCst) {
                let _ = DestroyWindow(hwnd);
            } else {
                request_cancel(state);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(Some(hwnd), TIMER_POLL);
            let host = state.host;
            let _ = DeleteObject(state.font.into());
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            let _ = PostMessageW(Some(host), WM_UPDATE_APPLIED, WPARAM(0), LPARAM(0));
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
            LRESULT(1)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn open(host: HWND, shared: Arc<ApplyShared>) -> bool {
    // SAFETY: 取本进程 exe 模块句柄（系统持有）；窗口类名与标题宽串都在本栈帧，
    // `CreateWindowExW` 只读不接管。
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let inst = HINSTANCE(instance.0);
        let class_name = p::wide("FZUpdateProgressWnd");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(progress_proc),
            hInstance: inst,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let title_w = p::wide(i18n::t("update_progress_title"));
        let width = 420;
        let height = 160;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let hwnd = match CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            w32::style(0x00C8_0000),
            (screen_w - width) / 2,
            (screen_h - height) / 2,
            width,
            height,
            Some(host),
            None,
            Some(inst),
            None,
        ) {
            Ok(h) => h,
            Err(_) => return false,
        };

        let dpi = p::dpi_of(hwnd);
        let font = p::font(crate::draw_util::FONT_FACE, 9.0, dpi, false);
        let label = child(
            hwnd,
            w!("STATIC"),
            &i18n::tf("update_phase_download", &[&shared.version]),
            w32::SS_LEFT,
            ID_STATUS,
            inst,
        );
        let bar = child(hwnd, w!("msctls_progress32"), "", 0, ID_BAR, inst);
        let cancel = child(
            hwnd,
            w!("BUTTON"),
            i18n::t("update_btn_cancel"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            ID_CANCEL,
            inst,
        );
        for control in [label, bar, cancel] {
            p::set_font(control, font);
        }
        let _ = SetWindowPos(label, None, 14, 14, 380, 24, SWP_NOZORDER | SWP_NOACTIVATE);
        let _ = SetWindowPos(bar, None, 14, 46, 380, 20, SWP_NOZORDER | SWP_NOACTIVATE);
        let _ = SetWindowPos(cancel, None, 320, 82, 74, 28, SWP_NOZORDER | SWP_NOACTIVATE);
        w32::send(bar, PBM_SETRANGE32, 0, 1000);

        let state = Box::new(ProgressWnd {
            host,
            shared,
            font,
            label,
            bar,
            cancel,
            cancel_requested: false,
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        SetTimer(Some(hwnd), TIMER_POLL, 100, None);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        true
    }
}
