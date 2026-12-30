//! 提权窗口警告气泡：原生 Win32 弹出气泡，带「不再提示」按钮写回 `enable_warnings_elevated_apps`。
//!
//! Win10/11 的 `Shell_NotifyIcon` 气泡不支持自定义按钮，因此用置顶工具窗口承载警告文案与按钮；
//! 按钮点击后经 `store::Store` 持久化关闭开关，之后本体不再弹该气泡。

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::store::Store;
use crate::w32;

const CLASS: &str = "rust-fancyzones-elevation-warning";
const ID_NO_MORE: usize = 1;
const TIMER_AUTO_HIDE: usize = 1;
const TIMEOUT_MS: u32 = 15_000;
const BASE_W: i32 = 360;
const BASE_H: i32 = 168;
const PAD: i32 = 16;
const BTN_W: i32 = 104;
const BTN_H: i32 = 28;

struct Bubble {
    title: String,
    body: String,
    font: HFONT,
    bold: HFONT,
    btn: HWND,
    scale: f32,
}

/// 显示警告气泡（同一时刻只保留一个实例；重复请求会替换旧气泡）。
pub(super) fn show(owner: HWND, title: &str, body: &str) {
    unsafe {
        let instance = match GetModuleHandleW(PCWSTR::null()) {
            Ok(h) => HINSTANCE(h.0),
            Err(_) => return,
        };
        let class = p::wide(CLASS);
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(bubble_proc),
            hInstance: instance,
            hbrBackground: HBRUSH((COLOR_INFOBK.0 as isize + 1) as *mut c_void),
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
        if let Ok(old) = FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) {
            if !old.0.is_null() {
                let _ = DestroyWindow(old);
            }
        }
        let scale = p::dpi_of(owner) as f32 / 96.0;
        let w = (BASE_W as f32 * scale).round() as i32;
        let h = (BASE_H as f32 * scale).round() as i32;
        let (x, y) = anchor(w, h);
        let data = Box::new(Bubble {
            title: title.to_string(),
            body: body.to_string(),
            font: HFONT::default(),
            bold: HFONT::default(),
            btn: HWND::default(),
            scale,
        });
        let hwnd = match CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            PCWSTR(class.as_ptr()),
            PCWSTR::null(),
            WS_POPUP | WS_BORDER,
            x,
            y,
            w,
            h,
            Some(owner),
            None,
            Some(instance),
            Some(Box::into_raw(data) as *const c_void),
        ) {
            Ok(h) => h,
            Err(_) => return,
        };
        let _ = SetTimer(Some(hwnd), TIMER_AUTO_HIDE, TIMEOUT_MS, None);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

/// 定位到任务栏上方右下角；任务栏隐藏或不可用时退回屏幕右下角。
fn anchor(w: i32, h: i32) -> (i32, i32) {
    unsafe {
        let rect = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null())
            .ok()
            .and_then(|taskbar| {
                let mut r = RECT::default();
                GetWindowRect(taskbar, &mut r).ok().map(|_| r)
            })
            .unwrap_or_default();
        let right = if rect.right > 0 {
            rect.right
        } else {
            GetSystemMetrics(SM_CXSCREEN)
        };
        let bottom = if rect.top > 0 {
            rect.top
        } else {
            GetSystemMetrics(SM_CYSCREEN)
        };
        (right - w - 12, bottom - h - 12)
    }
}

/// 按钮写回：通过 `Store` 关闭提权窗口警告开关并走备份/校验落盘。
fn dismiss_warnings() {
    let mut store = Store::load();
    store.disable_elevated_warnings();
    let _ = store.save();
}

unsafe extern "system" fn bubble_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let create = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Bubble;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let bubble = &mut *ptr;
    match msg {
        WM_CREATE => {
            let dpi = p::dpi_of(hwnd);
            bubble.font = p::font("Microsoft YaHei UI", 9.0, dpi, false);
            bubble.bold = p::font("Microsoft YaHei UI", 11.0, dpi, true);
            let pad = (PAD as f32 * bubble.scale).round() as i32;
            let bw = (BTN_W as f32 * bubble.scale).round() as i32;
            let bh = (BTN_H as f32 * bubble.scale).round() as i32;
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let inst = HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0);
            bubble.btn = p::child_window(
                hwnd,
                w!("BUTTON"),
                i18n::t("elevated_warn_dismiss"),
                WS_TABSTOP.0 | w32::BS_PUSHBUTTON,
                0,
                ID_NO_MORE,
                inst,
            );
            p::set_font(bubble.btn, bubble.font);
            let _ = SetWindowPos(
                bubble.btn,
                None,
                rect.right - pad - bw,
                rect.bottom - pad - bh,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            FillRect(
                hdc,
                &rect,
                HBRUSH((COLOR_INFOBK.0 as isize + 1) as *mut c_void),
            );
            LRESULT(1)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let pad = (PAD as f32 * bubble.scale).round() as i32;
            let mut area = RECT {
                left: pad,
                top: pad,
                right: ps.rcPaint.right - pad,
                bottom: ps.rcPaint.bottom - pad,
            };
            let old = SelectObject(hdc, bubble.bold.into());
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(GetSysColor(COLOR_INFOTEXT)));
            let mut title = p::wide(&bubble.title);
            DrawTextW(
                hdc,
                &mut title,
                &mut area,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            area.top += (30.0 * bubble.scale).round() as i32;
            SelectObject(hdc, bubble.font.into());
            let mut body = p::wide(&bubble.body);
            DrawTextW(
                hdc,
                &mut body,
                &mut area,
                DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
            );
            SelectObject(hdc, old);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_COMMAND if (wparam.0 & 0xFFFF) == ID_NO_MORE => {
            dismiss_warnings();
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_AUTO_HIDE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(Some(hwnd), TIMER_AUTO_HIDE);
            let _ = DeleteObject(bubble.font.into());
            let _ = DeleteObject(bubble.bold.into());
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
