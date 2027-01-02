//! 托盘右键菜单：构建菜单、跟踪选择并分发命令（语言子菜单见 `tray_menu_lang.rs`）。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::store;
use crate::{i18n, shortcut, ui};

use super::Tray;

#[path = "tray_menu_lang.rs"]
mod lang;

const ID_EDITOR: usize = 1;
const ID_SETTINGS: usize = 2;
const ID_RESTART: usize = 3;
const ID_CONFIG: usize = 4;
const ID_AUTOSTART: usize = 5;
const ID_EXIT: usize = 6;
const ID_UPDATE: usize = 7;

/// 菜单项：(标志, 命令 ID, 词条键)；分隔线只看标志。
type MenuItem = (MENU_ITEM_FLAGS, usize, &'static str);

impl Tray {
    pub(super) fn show_menu(&mut self) {
        // SAFETY: `menu` 由 `CreatePopupMenu` 新建、本函数独占，`TrackPopupMenu` 之后
        // `DestroyMenu` 释放一次；各菜单项文本是当场 `p::wide` 的局部量，只在本调用内读。
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };

            let bold = MF_STRING | MF_DEFAULT;
            let auto = if shortcut::exists() {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            append_items(
                menu,
                &[
                    (bold, ID_EDITOR, "tray_menu_editor"),
                    (MF_STRING, ID_SETTINGS, "tray_menu_settings"),
                    (MF_STRING, ID_RESTART, "tray_menu_restart"),
                    (MF_STRING, ID_CONFIG, "tray_menu_config"),
                    (MF_STRING, ID_UPDATE, "tray_menu_update"),
                ],
            );
            // 语言子菜单位于「检查更新」之后、分隔线之前；子菜单标题与项文案按当前语言现取
            lang::append_language_menu(menu);
            append_items(
                menu,
                &[
                    (MF_SEPARATOR, 0, ""),
                    (auto, ID_AUTOSTART, "tray_menu_autostart"),
                    (MF_SEPARATOR, 0, ""),
                    (MF_STRING, ID_EXIT, "tray_menu_exit"),
                ],
            );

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
        // 语言项（ID 20–30）由子模块处理：写偏好 + 立即切换 + 通知面板
        if lang::dispatch(id) {
            return;
        }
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

fn append_items(menu: HMENU, items: &[MenuItem]) {
    // SAFETY: `menu` 由调用方持有的活菜单句柄；`AppendMenuW` 只拷贝文本内容，
    // 宽串 `text` 在每次迭代内活到调用返回。
    unsafe {
        for &(flags, id, key) in items {
            if flags == MF_SEPARATOR {
                let _ = AppendMenuW(menu, flags, 0, PCWSTR::null());
            } else {
                let text = p::wide(i18n::t(key));
                let _ = AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr()));
            }
        }
    }
}

fn open_config_folder() {
    let dir = store::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    p::shell_open(&dir.to_string_lossy(), None);
}
