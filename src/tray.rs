//! 托盘宿主：通知区图标、右键菜单、开机自启、拉起/结束 FancyZones 本体。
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
use tray_wnd::{pump_messages, tray_proc};

const WM_TRAY: u32 = WM_APP + 1;
/// 第二次启动带 `--settings` 时投递给已运行实例：打开（或激活）设置面板。
pub(super) const WM_OPEN_SETTINGS: u32 = WM_APP + 4;
const TIMER_OPEN_SETTINGS: usize = 2;
const TIMER_AUTO_UPDATE: usize = 3;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// 向运行中的托盘隐藏窗口投递“打开设置面板”请求；未找到运行实例返回 false。
pub fn request_open_settings() -> bool {
    unsafe {
        let class = p::wide("FancyZonesTrayHost");
        match FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) {
            Ok(hwnd) if !hwnd.0.is_null() => {
                PostMessageW(Some(hwnd), WM_OPEN_SETTINGS, WPARAM(0), LPARAM(0)).is_ok()
            }
            _ => false,
        }
    }
}

struct Tray {
    hwnd: HWND,
    icon: HICON,
    added: bool,
    last_start: Option<Instant>,
    autostart: bool,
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
        copy_wide(&mut nid.szTip, "FancyZones");
        nid
    }

    fn add_icon(&mut self) {
        if self.added {
            return;
        }
        unsafe {
            let nid = self.nid();
            self.added = Shell_NotifyIconW(NIM_ADD, &nid).as_bool();
        }
    }

    fn re_add_icon(&mut self) {
        self.added = false;
        self.add_icon();
    }

    fn balloon(&self, title: &str, text: &str) {
        self.balloon_with(title, text, false);
    }

    /// 普通信息气泡（自动更新提示等），区别于默认的错误图标。
    fn balloon_info(&self, title: &str, text: &str) {
        self.balloon_with(title, text, true);
    }

    fn balloon_with(&self, title: &str, text: &str, info: bool) {
        if !self.added {
            return;
        }
        unsafe {
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: 1,
                uFlags: NIF_INFO,
                dwInfoFlags: if info { NIIF_INFO } else { NIIF_ERROR },
                ..Default::default()
            };
            copy_wide(&mut nid.szInfoTitle, title);
            copy_wide(&mut nid.szInfo, text);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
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

        let class_name = p::wide("FancyZonesTrayHost");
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
            w!("FancyZones"),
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
            icon: icon::tray_icon(icon_size),
            added: false,
            last_start: None,
            autostart: false,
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
