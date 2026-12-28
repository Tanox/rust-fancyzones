//! 托盘动作：本体/编辑器进程管理、开机自启与退出清理。

use std::time::Instant;

use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::{i18n, shortcut};

use super::Tray;

impl Tray {
    fn exe_dir(&self) -> String {
        p::exe_dir()
    }

    fn fz_path(&self) -> String {
        format!("{}\\FancyZonesCore.exe", self.exe_dir())
    }

    fn editor_path(&self) -> String {
        format!("{}\\PowerToys.FancyZonesEditor.exe", self.exe_dir())
    }

    pub(super) fn start_fz(&mut self) {
        let exe = self.fz_path();
        if !std::path::Path::new(&exe).exists() {
            let dir = self.exe_dir();
            self.balloon(i18n::t("tray_no_fz"), &i18n::tf("tray_no_fz_body", &[&dir]));
            return;
        }

        if !p::pids_by_name("FancyZonesCore").is_empty() {
            return;
        }

        // 工作目录必须是程序目录：本体按相对路径拉起编辑器
        if p::shell_open(&exe, Some(&self.exe_dir())) {
            self.last_start = Some(Instant::now());
        } else {
            self.balloon(
                i18n::t("tray_start_failed"),
                i18n::t("tray_start_failed_body"),
            );
        }
    }

    pub(super) fn stop_fz(&mut self) {
        let dir = p::exe_dir();
        p::kill_in_dir("FancyZonesCore", std::path::Path::new(&dir));
        std::thread::sleep(std::time::Duration::from_millis(300));
    }

    pub(super) fn open_editor(&mut self) {
        if p::pids_by_name("FancyZonesCore").is_empty() {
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

    pub(super) fn toggle_autostart(&mut self) {
        if shortcut::exists() {
            shortcut::delete();
            self.autostart = false;
        } else {
            let exe = format!("{}\\FancyZonesTray.exe", self.exe_dir());
            self.autostart = shortcut::create(&exe, &self.exe_dir());
        }
    }

    /// 程序搬过目录后旧快捷方式会指向不存在的位置，需要重建。
    pub(super) fn ensure_autostart(&mut self) {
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
    pub(super) fn quit_for_update(&mut self) {
        unsafe {
            if self.added {
                let nid = self.nid();
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                self.added = false;
            }
            PostQuitMessage(0);
        }
    }

    /// 销毁窗口时移除通知区图标并释放图标句柄（`Box<Tray>` 由调用方回收）。
    pub(super) fn cleanup(&mut self) {
        unsafe {
            if self.added {
                let nid = self.nid();
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                self.added = false;
            }
            if !self.icon.0.is_null() {
                let _ = DestroyIcon(self.icon);
                self.icon = HICON::default();
            }
        }
    }

    pub(super) fn exit(&mut self) {
        // 模态确认期间托盘窗口过程不得重入持有 &mut Tray
        let answer = {
            let _guard = crate::reentry::ModalGuard::enter();
            p::msg(
                Some(self.hwnd),
                i18n::t("tray_exit_ask"),
                i18n::t("tray_exit_title"),
                MB_YESNOCANCEL | MB_ICONQUESTION,
            )
        };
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
