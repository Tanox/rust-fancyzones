//! 提权窗口警告气泡：原生 Win32 弹出气泡，带「不再提示」按钮写回 `enable_warnings_elevated_apps`。
//!
//! Win10/11 的 `Shell_NotifyIcon` 气泡不支持自定义按钮，因此用置顶工具窗口承载警告文案与按钮；
//! 按钮点击后经 `store::Store` 持久化关闭开关，之后本体不再弹该气泡。

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::store::Store;

#[path = "tray_warning_paint.rs"]
mod paint;

const CLASS: &str = "rust-fancyzones-elevation-warning";
const ID_NO_MORE: usize = 1;
const TIMER_AUTO_HIDE: usize = 1;
const TIMEOUT_MS: u32 = 15_000;
const BASE_W: i32 = 360;
const BASE_H: i32 = 168;
const PAD: i32 = 16;
const BTN_W: i32 = 104;
const BTN_H: i32 = 28;

pub(super) struct Bubble {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) font: HFONT,
    pub(super) bold: HFONT,
    pub(super) btn: HWND,
    pub(super) scale: f32,
}

/// 显示警告气泡（同一时刻只保留一个实例；重复请求会替换旧气泡）。
pub(super) fn show(owner: HWND, title: &str, body: &str) {
    // SAFETY: 取本进程 exe 模块句柄（系统持有）；随后的窗口类与标题/正文宽串都在本栈帧
    // 或已由调用方持有，`CreateWindowExW` 只读不接管。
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
        let scale = crate::draw_util::dpi_scale(p::dpi_of(owner));
        let w = (BASE_W as f32 * scale).round() as i32;
        let h = (BASE_H as f32 * scale).round() as i32;
        let (x, y) = paint::anchor(w, h);
        let data = Box::new(Bubble {
            title: title.to_string(),
            body: body.to_string(),
            font: HFONT::default(),
            bold: HFONT::default(),
            btn: HWND::default(),
            scale,
        });
        let raw = Box::into_raw(data);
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
            Some(raw as *const c_void),
        ) {
            Ok(h) => h,
            Err(_) => {
                // 窗口没建成：`WM_DESTROY` 不会来，这里自己回收 `Box`，否则每次失败都漏一块内存
                drop(Box::from_raw(raw));
                return;
            }
        };
        let _ = SetTimer(Some(hwnd), TIMER_AUTO_HIDE, TIMEOUT_MS, None);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

/// 按钮写回：通过 `Store` 关闭提权窗口警告开关并走备份/校验落盘。
/// 返回 `false` 表示保存失败（调用方保留气泡，让用户能再点一次）。
fn dismiss_warnings() -> bool {
    let mut store = Store::load();
    store.disable_elevated_warnings();
    match store.save() {
        Ok(()) => true,
        Err(err) => {
            crate::fzcore::app::app_runtime::log(&format!("保存「不再提示提权窗口」失败：{err}"));
            false
        }
    }
}

/// # Safety
///
/// 窗口过程：只由系统在气泡窗口的消息循环里调用；`GWLP_USERDATA` 里的 `Box<Bubble>`
/// 由创建方放入，`WM_NCDESTROY` 前在本过程里回收。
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
            bubble.font = p::font(crate::draw_util::FONT_FACE, 9.0, dpi, false);
            bubble.bold = p::font(crate::draw_util::FONT_FACE, 11.0, dpi, true);
            paint::create_button(hwnd, bubble);
            LRESULT(0)
        }
        WM_ERASEBKGND => paint::erase_background(hwnd, wparam),
        WM_PAINT => {
            paint::paint(hwnd, bubble);
            LRESULT(0)
        }
        WM_COMMAND if (wparam.0 & 0xFFFF) == ID_NO_MORE => {
            // 存盘失败时保留气泡：用户还能再点一次，不会以为已经生效
            if dismiss_warnings() {
                let _ = DestroyWindow(hwnd);
            }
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
