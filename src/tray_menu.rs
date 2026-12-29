//! 托盘右键菜单：构建菜单、跟踪选择并分发命令。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::store;
use crate::{i18n, shortcut, ui};

use super::Tray;

const ID_EDITOR: usize = 1;
const ID_SETTINGS: usize = 2;
const ID_RESTART: usize = 3;
const ID_CONFIG: usize = 4;
const ID_AUTOSTART: usize = 5;
const ID_EXIT: usize = 6;
const ID_UPDATE: usize = 7;

impl Tray {
    pub(super) fn show_menu(&mut self) {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };

            let bold = MF_STRING | MF_DEFAULT;
            let auto = if shortcut::exists() {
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
            // 跟踪菜单是模态循环：期间托盘窗口过程可能重入，禁止再构造 &mut Tray
            let cmd = {
                let _guard = crate::reentry::ModalGuard::enter();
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
                cmd
            };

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
}

fn open_config_folder() {
    let dir = store::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    p::shell_open(&dir.to_string_lossy(), None);
}
