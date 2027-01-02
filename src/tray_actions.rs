//! 托盘动作：本体/编辑器进程管理、开机自启与退出清理。

use std::time::{Duration, Instant};

use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::{i18n, shortcut};

use super::Tray;

/// 等本体隐藏窗口出现（`timeout_ms` 上限，50ms 步进）；超时直接返回，不报错。
fn wait_core_window(timeout_ms: u64) {
    const STEP_MS: u64 = 50;
    let mut waited = 0;
    while waited < timeout_ms {
        if p::hwnd_by_class(crate::role::CORE_WINDOW_CLASS).is_some() {
            return;
        }
        std::thread::sleep(Duration::from_millis(STEP_MS));
        waited += STEP_MS;
    }
}

impl Tray {
    fn exe_dir(&self) -> String {
        p::exe_dir()
    }

    fn fz_path(&self) -> String {
        format!("{}\\rust-fancyzones.exe", self.exe_dir())
    }

    pub(super) fn start_fz(&mut self) {
        if !p::pids_by_class(crate::role::CORE_WINDOW_CLASS).is_empty() {
            return;
        }
        // 单一可执行文件带 `--core` 参数启动本体角色，工作目录固定为程序目录
        let exe = self.fz_path();
        if p::shell_open_args(&exe, crate::role::CORE_FLAG, Some(&self.exe_dir())) {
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
        p::kill_class_in_dir(crate::role::CORE_WINDOW_CLASS, std::path::Path::new(&dir));
        std::thread::sleep(std::time::Duration::from_millis(300));
    }

    pub(super) fn open_editor(&mut self) {
        if p::pids_by_class(crate::role::CORE_WINDOW_CLASS).is_empty() {
            self.start_fz();
        }
        // 等本体窗口就绪（≤1s）：就绪后同步请求本体重写编辑器参数，再拉起编辑器
        wait_core_window(1000);
        if !crate::fzcore::editor::launch_editor_with_params() {
            self.balloon(
                i18n::t("tray_editor_failed"),
                i18n::t("tray_start_failed_body"),
            );
        }
    }

    pub(super) fn toggle_autostart(&mut self) {
        let exe = format!("{}\\rust-fancyzones.exe", self.exe_dir());
        shortcut::apply(!shortcut::exists(), &exe, &self.exe_dir());
    }

    /// 程序搬过目录后旧快捷方式会指向不存在的位置：仅此时重建，缺失则保持关闭。
    /// 旧版 `FancyZones.lnk` 则在启动时迁移为 `rust-fancyzones.lnk` 并清理残留。
    pub(super) fn ensure_autostart(&mut self) {
        let exe = format!("{}\\rust-fancyzones.exe", self.exe_dir());
        if shortcut::remove_legacy() {
            shortcut::create(&exe, &self.exe_dir());
            return;
        }
        if !shortcut::exists() {
            return;
        }
        shortcut::apply(true, &exe, &self.exe_dir());
    }

    /// 更新助手已接管替换：移除托盘图标并退出宿主，由助手拉起新版本。
    pub(super) fn quit_for_update(&mut self) {
        // SAFETY: 删除的图标是本结构体 `nid` 里登记的同一个（`added` 为真才登记过），
        // 删完立刻把 `added` 清掉，避免重复删除。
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
        // SAFETY: 销毁前移除通知区图标并 `DestroyIcon` 释放本模块创建的图标句柄；
        // 只释放自己创建的一次性句柄，`Box<Tray>` 由调用方回收。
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

        // SAFETY: 与 `quit_for_update` 相同的语义——删登记过的同一个图标，然后清 `added`；
        // 退出前保住托盘区不留残影。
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
