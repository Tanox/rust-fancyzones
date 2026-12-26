//! 托盘宿主：通知区图标、右键菜单、开机自启、拉起/结束 FancyZones 本体。

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::store;
use crate::{i18n, icon, shortcut, ui};

const WM_TRAY: u32 = WM_APP + 1;
const TIMER_OPEN_SETTINGS: usize = 2;
const TIMER_AUTO_UPDATE: usize = 3;

const ID_EDITOR: usize = 1;
const ID_SETTINGS: usize = 2;
const ID_RESTART: usize = 3;
const ID_CONFIG: usize = 4;
const ID_AUTOSTART: usize = 5;
const ID_EXIT: usize = 6;
const ID_UPDATE: usize = 7;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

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

    fn show_menu(&mut self) {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };

            let bold = MF_STRING | MF_DEFAULT;
            let auto = if self.autostart {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            for (flags, id, key) in [
                (bold, ID_EDITOR, "tray_menu_editor"),
                (MF_STRING, ID_SETTINGS, "tray_menu_settings"),
                (MF_STRING, ID_RESTART, "tray_menu_restart"),
                (MF_STRING, ID_CONFIG, "tray_menu_config"),
                (MF_STRING, ID_UPDATE, "tray_menu_update"),
                (MF_SEPARATOR, 0, ""),
                (auto, ID_AUTOSTART, "tray_menu_autostart"),
                (MF_SEPARATOR, 0, ""),
                (MF_STRING, ID_EXIT, "tray_menu_exit"),
            ] {
                if flags == MF_SEPARATOR {
                    let _ = AppendMenuW(menu, flags, 0, PCWSTR::null());
                } else {
                    let text = p::wide(i18n::t(key));
                    let _ = AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr()));
                }
            }

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);

            // 不先 SetForegroundWindow，菜单会点一下就消失
            let _ = SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN,
                pt.x,
                pt.y,
                Some(0),
                self.hwnd,
                None,
            )
            .0 as usize;
            let _ = PostMessageW(Some(self.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);

            if cmd != 0 {
                self.on_command(cmd);
            }
        }
    }

    fn on_command(&mut self, id: usize) {
        match id {
            ID_EDITOR => self.open_editor(),
            ID_SETTINGS => {
                ui::open();
            }
            ID_RESTART => {
                self.stop_fz();
                self.start_fz();
            }
            ID_CONFIG => open_config_folder(),
            ID_UPDATE => crate::update_ui::request_check(false),
            ID_AUTOSTART => self.toggle_autostart(),
            ID_EXIT => self.exit(),
            _ => {}
        }
    }

    fn exe_dir(&self) -> String {
        p::exe_dir()
    }

    fn fz_path(&self) -> String {
        format!("{}\\PowerToys.FancyZones.exe", self.exe_dir())
    }

    fn editor_path(&self) -> String {
        format!("{}\\PowerToys.FancyZonesEditor.exe", self.exe_dir())
    }

    fn start_fz(&mut self) {
        let exe = self.fz_path();
        if !std::path::Path::new(&exe).exists() {
            let dir = self.exe_dir();
            self.balloon(i18n::t("tray_no_fz"), &i18n::tf("tray_no_fz_body", &[&dir]));
            return;
        }

        if !p::pids_by_name("PowerToys.FancyZones").is_empty() {
            return;
        }

        // 工作目录必须是程序目录：本体按文件名 ShellExecuteEx 拉起编辑器
        if p::shell_open(&exe, Some(&self.exe_dir())) {
            self.last_start = Some(Instant::now());
        } else {
            self.balloon(
                i18n::t("tray_start_failed"),
                i18n::t("tray_start_failed_body"),
            );
        }
    }

    fn stop_fz(&mut self) {
        p::kill_by_name("PowerToys.FancyZones");
        std::thread::sleep(std::time::Duration::from_millis(300));
    }

    fn open_editor(&mut self) {
        if p::pids_by_name("PowerToys.FancyZones").is_empty() {
            self.start_fz();
        }
        if let Some(start) = self.last_start {
            if start.elapsed().as_millis() < 800 {
                std::thread::sleep(std::time::Duration::from_millis(800));
            }
        }

        let editor = self.editor_path();
        if !std::path::Path::new(&editor).exists() {
            self.balloon(
                i18n::t("tray_no_editor"),
                &i18n::tf("tray_no_editor_body", &[&editor]),
            );
            return;
        }
        if !p::shell_open(&editor, Some(&self.exe_dir())) {
            self.balloon(
                i18n::t("tray_editor_failed"),
                i18n::t("tray_start_failed_body"),
            );
        }
    }

    fn toggle_autostart(&mut self) {
        if shortcut::exists() {
            shortcut::delete();
            self.autostart = false;
        } else {
            let exe = format!("{}\\FancyZonesTray.exe", self.exe_dir());
            self.autostart = shortcut::create(&exe, &self.exe_dir());
        }
    }

    /// 程序搬过目录后旧快捷方式会指向不存在的位置，需要重建。
    fn ensure_autostart(&mut self) {
        let exe = format!("{}\\FancyZonesTray.exe", self.exe_dir());
        if shortcut::exists() {
            match shortcut::read_target(&shortcut::shortcut_path()) {
                Some(target) if target.eq_ignore_ascii_case(&exe) => {
                    self.autostart = true;
                    return;
                }
                _ => {
                    shortcut::delete();
                }
            }
        }
        self.autostart = shortcut::create(&exe, &self.exe_dir());
    }

    /// 更新助手已接管替换：移除托盘图标并退出宿主，由助手拉起新版本。
    fn quit_for_update(&mut self) {
        unsafe {
            if self.added {
                let nid = self.nid();
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                self.added = false;
            }
            PostQuitMessage(0);
        }
    }

    fn exit(&mut self) {
        let answer = p::msg(
            Some(self.hwnd),
            i18n::t("tray_exit_ask"),
            i18n::t("tray_exit_title"),
            MB_YESNOCANCEL | MB_ICONQUESTION,
        );
        if answer == IDCANCEL {
            return;
        }
        if answer == IDYES {
            self.stop_fz();
        }

        unsafe {
            if self.added {
                let nid = self.nid();
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                self.added = false;
            }
            PostQuitMessage(0);
        }
    }
}

fn open_config_folder() {
    let dir = store::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    p::shell_open(&dir.to_string_lossy(), None);
}

fn copy_wide(dest: &mut [u16], text: &str) {
    let src: Vec<u16> = text.encode_utf16().collect();
    let n = src.len().min(dest.len().saturating_sub(1));
    dest[..n].copy_from_slice(&src[..n]);
    dest[n] = 0;
}

unsafe extern "system" fn tray_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Tray;

    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let tray = &mut *ptr;

    match msg {
        WM_TRAY => {
            match lparam.0 as u32 {
                WM_LBUTTONDBLCLK => tray.open_editor(),
                WM_RBUTTONUP | WM_CONTEXTMENU => tray.show_menu(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_OPEN_SETTINGS => {
            let _ = KillTimer(Some(hwnd), TIMER_OPEN_SETTINGS);
            ui::open();
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_AUTO_UPDATE => {
            let _ = KillTimer(Some(hwnd), TIMER_AUTO_UPDATE);
            crate::update_ui::request_check(true);
            LRESULT(0)
        }
        m if m == crate::update_ui::WM_UPDATE_CHECKED => {
            if let crate::update_ui::CheckUiAction::Balloon { title, body } =
                crate::update_ui::handle_checked()
            {
                tray.balloon_info(&title, &body);
            }
            LRESULT(0)
        }
        m if m == crate::update_ui::WM_UPDATE_APPLIED => {
            match crate::update_ui::handle_applied() {
                crate::update_ui::ApplyOutcome::Restart => tray.quit_for_update(),
                crate::update_ui::ApplyOutcome::Cancelled => {}
                crate::update_ui::ApplyOutcome::Failed(err) => {
                    let text = i18n::tf("update_failed", &[&err]);
                    p::msg(
                        Some(tray.hwnd),
                        &text,
                        i18n::t("update_title"),
                        MB_OK | MB_ICONWARNING,
                    );
                }
            }
            LRESULT(0)
        }
        m if m == TASKBAR_CREATED.load(Ordering::SeqCst) && m != 0 => {
            tray.re_add_icon();
            LRESULT(0)
        }
        WM_ENDSESSION => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run(open_settings: bool) {
    unsafe {
        let instance = match GetModuleHandleW(PCWSTR::null()) {
            Ok(h) => h,
            Err(_) => return,
        };

        let class_name = p::wide("FancyZonesTrayHost");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(tray_proc),
            hInstance: HINSTANCE(instance.0),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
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
        let state = &mut *raw;

        state.add_icon();
        state.ensure_autostart();
        state.start_fz();

        // 更新交互通过隐藏的托盘窗口收发消息；启动后清理上次更新残留的临时目录
        crate::update_ui::set_host(hwnd);
        crate::update::cleanup_temp_later();
        // 延迟后台检查更新（不打扰用户，仅气泡提示）
        SetTimer(Some(hwnd), TIMER_AUTO_UPDATE, 3000, None);

        if open_settings {
            // 消息循环起来之后再开面板，避免窗口创建了却看不见
            SetTimer(Some(hwnd), TIMER_OPEN_SETTINGS, 250, None);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if !ui::dispatch_dialog_message(&mut msg) {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}
