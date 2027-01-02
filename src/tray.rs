//! 托盘宿主：通知区图标、右键菜单、开机自启、拉起/结束 rust-fancyzones 本体。
//! 菜单、动作与窗口过程分别位于 `tray_menu`、`tray_actions`、`tray_wnd` 子模块。

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::icon;
use crate::platform as p;

#[path = "tray_actions.rs"]
mod tray_actions;
#[path = "tray_menu.rs"]
mod tray_menu;
#[path = "tray_wnd.rs"]
mod tray_wnd;
pub(super) use crate::wm_app_ids::tray::WM_TRAY;
use tray_wnd::{pump_messages, tray_proc};
pub use tray_wnd::{request_open_settings, WM_ELEVATION_WARNING};

const TIMER_OPEN_SETTINGS: usize = 2;
const TIMER_AUTO_UPDATE: usize = 3;
/// 模态重入期间延后重投更新结果消息的轮询定时器。
const TIMER_UPDATE_DEFER: usize = 4;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

struct Tray {
    hwnd: HWND,
    icon: HICON,
    added: bool,
    last_start: Option<Instant>,
}

impl Tray {
    fn nid(&self) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        copy_wide(&mut nid.szTip, "rust-fancyzones");
        nid
    }

    fn add_icon(&mut self) {
        if self.added {
            return;
        }
        unsafe {
            let nid = self.nid(); // SAFETY: `cbSize`/句柄由 `self` 填好，本调用只读；结果写回 `self.added`。
            self.added = Shell_NotifyIconW(NIM_ADD, &nid).as_bool();
        }
    }

    fn re_add_icon(&mut self) {
        self.added = false;
        self.add_icon();
    }

    fn balloon(&self, title: &str, text: &str) {
        self.balloon_icon(title, text, NIIF_ERROR);
    }

    /// 普通信息气泡（自动更新提示等），区别于默认的错误图标。
    fn balloon_info(&self, title: &str, text: &str) {
        self.balloon_icon(title, text, NIIF_INFO);
    }

    /// 警告气泡（本体放弃吸附提权窗口时的提示，带「不再提示」按钮）。
    fn balloon_warning(&self, title: &str, text: &str) {
        crate::tray_warning::show(self.hwnd, title, text);
    }

    fn balloon_icon(&self, title: &str, text: &str, icon: NOTIFY_ICON_INFOTIP_FLAGS) {
        if !self.added {
            return;
        }
        unsafe {
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: 1,
                uFlags: NIF_INFO,
                dwInfoFlags: icon,
                ..Default::default()
            };
            copy_wide(&mut nid.szInfoTitle, title);
            copy_wide(&mut nid.szInfo, text);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid); // SAFETY: `nid` 的 `cbSize` 已填、宽串带结尾 NUL。
        }
    }
}

fn copy_wide(dest: &mut [u16], text: &str) {
    let src: Vec<u16> = text.encode_utf16().collect();
    let n = src.len().min(dest.len().saturating_sub(1));
    dest[..n].copy_from_slice(&src[..n]);
    dest[n] = 0;
}

pub fn run(open_settings: bool) {
    unsafe {
        let instance = match GetModuleHandleW(PCWSTR::null()) {
            Ok(h) => h,
            Err(_) => return,
        };

        // SAFETY: 传空名取本模块句柄、无指针入参，失败走 `Err` 分支；`class_name` 宽串活到调用返回。
        let class_name = p::wide("rust-fancyzones-host");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(tray_proc),
            hInstance: HINSTANCE(instance.0),
            hIcon: icon::app_icon(GetSystemMetrics(SM_CXICON)),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIconSm: icon::app_icon(GetSystemMetrics(SM_CXSMICON)),
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            return;
        }

        let hwnd = match CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            w!("rust-fancyzones"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(HINSTANCE(instance.0)),
            None,
        ) {
            Ok(h) => h,
            Err(_) => return,
        };

        let icon_size = {
            let s = GetSystemMetrics(SM_CXSMICON);
            if s > 0 {
                s
            } else {
                16
            }
        };

        let tray = Box::new(Tray {
            hwnd,
            icon: icon::tray_icon_preferred(icon_size),
            added: false,
            last_start: None,
        });

        let registry_name = p::wide("TaskbarCreated");
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(PCWSTR(registry_name.as_ptr())),
            Ordering::SeqCst,
        );

        let raw = Box::into_raw(tray);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw as isize);
        {
            let state = &mut *raw;
            state.add_icon();
            state.ensure_autostart();
            state.start_fz();
        }

        // 更新交互通过隐藏的托盘窗口收发消息；启动后清理上次更新残留的临时目录
        crate::update_ui::set_host(hwnd);
        crate::update::cleanup_temp_later();
        // 延迟后台检查更新（不打扰用户，仅气泡提示）
        SetTimer(Some(hwnd), TIMER_AUTO_UPDATE, 3000, None);

        if open_settings {
            // 消息循环起来之后再开面板，避免窗口创建了却看不见
            SetTimer(Some(hwnd), TIMER_OPEN_SETTINGS, 250, None);
        }

        pump_messages(hwnd);
    }
}
