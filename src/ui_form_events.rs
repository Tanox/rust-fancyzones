//! 设置面板命令与通知处理：按钮/控件事件分发、标签页切换与列表自定义绘制。

use windows::Win32::Foundation::*;
use windows::Win32::UI::Controls::NMHDR;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::store;
use crate::w32::{self, NmLvCustomDraw};

use super::super::{
    toggle, Form, ID_APPLY_LAYOUT, ID_AUTOSTART_TOGGLE, ID_CHECK_UPDATE, ID_CLOSE, ID_COLOR,
    ID_COLOR_BASE, ID_COMBO_BASE, ID_EDIT, ID_EXPORT_BACKUP, ID_INT_BASE, ID_OPEN_BACKUP_DIR,
    ID_OPEN_CFG, ID_OPEN_HOME, ID_OPEN_LICENSE, ID_RESTORE_BACKUP, ID_SAVE, ID_TOGGLE_BASE,
};

pub(super) unsafe fn handle_command(form: &mut Form, hwnd: HWND, wparam: WPARAM) -> LRESULT {
    let id = wparam.0 & 0xFFFF;
    let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
    if id == ID_SAVE {
        let _ = form.save();
    } else if id == ID_CLOSE {
        SendMessageW(hwnd, WM_CLOSE, Some(WPARAM(0)), Some(LPARAM(0)));
    } else if id == ID_CHECK_UPDATE {
        crate::update_ui::request_check(false);
    } else if id == ID_OPEN_HOME {
        p::shell_open("https://github.com/sutchan/rust-fancyzones", None);
    } else if id == ID_OPEN_LICENSE {
        let file = format!("{}\\LICENSE", p::exe_dir());
        if std::path::Path::new(&file).exists() {
            p::shell_open(&file, None);
        }
    } else if id == ID_OPEN_CFG {
        let file = store::settings_file();
        if !file.exists() {
            let _guard = crate::reentry::ModalGuard::enter();
            p::msg(
                Some(hwnd),
                i18n::t("no_settings_yet"),
                i18n::t("app_title"),
                MB_OK | MB_ICONWARNING,
            );
        } else {
            p::shell_open(&file.to_string_lossy(), None);
        }
    } else if id == ID_EXPORT_BACKUP && code == w32::BN_CLICKED {
        form.export_backup();
    } else if id == ID_RESTORE_BACKUP && code == w32::BN_CLICKED {
        form.restore_backup();
    } else if id == ID_OPEN_BACKUP_DIR && code == w32::BN_CLICKED {
        form.open_backup_dir();
    } else if id == ID_COLOR {
        form.pick_color();
    } else if id >= ID_COLOR_BASE
        && id < ID_COLOR_BASE + form.colors.len()
        && code == w32::BN_CLICKED
    {
        form.pick_color_at(id - ID_COLOR_BASE);
    } else if id == ID_APPLY_LAYOUT {
        form.apply_selected_layout();
    } else if (id == ID_EDIT && code == w32::EN_CHANGE)
        || (id >= ID_INT_BASE && id < ID_INT_BASE + form.ints.len() && code == w32::EN_CHANGE)
        || (id >= ID_COMBO_BASE
            && id < ID_COMBO_BASE + form.combos.len()
            && code == w32::CBN_SELCHANGE)
    {
        form.dirty = true;
    } else if ((id >= ID_TOGGLE_BASE && id < ID_TOGGLE_BASE + form.toggles.len())
        || id == ID_AUTOSTART_TOGGLE)
        && code == w32::BN_CLICKED
    {
        // 自绘开关自己翻转状态（系统不认识 BS_OWNERDRAW 的选中态）
        let control = if id == ID_AUTOSTART_TOGGLE {
            form.autostart_box
        } else {
            form.toggles[id - ID_TOGGLE_BASE].1
        };
        toggle::click(control);
        form.dirty = true;
    }
    LRESULT(0)
}

pub(super) unsafe fn handle_notify(form: &mut Form, lparam: LPARAM) -> LRESULT {
    let header = &*(lparam.0 as *const NMHDR);
    if header.hwndFrom == form.tab {
        if header.code == w32::TCN_SELCHANGE {
            let index = w32::send(form.tab, w32::TCM_GETCURSEL, 0, 0);
            if index >= 0 {
                form.select_tab(index as usize);
            }
        }
        return LRESULT(0);
    }
    if header.hwndFrom == form.list {
        if header.code == w32::NM_DBLCLK_CODE {
            form.list_double_click();
            return LRESULT(0);
        }
        if header.code == w32::NM_CUSTOMDRAW_CODE {
            let draw = &mut *(lparam.0 as *mut NmLvCustomDraw);
            if draw.nmcd.dw_draw_stage == w32::CDDS_PREPAINT_VALUE {
                return LRESULT(w32::CDRF_NOTIFYITEMDRAW);
            }
            if draw.nmcd.dw_draw_stage == w32::CDDS_ITEMPREPAINT_VALUE {
                let index = draw.nmcd.dw_item_spec;
                if form.gray.get(index).copied().unwrap_or(false) {
                    draw.clr_text = 0x0080_8080;
                    return LRESULT(w32::CDRF_NEWFONT);
                }
            }
        }
    }
    LRESULT(0)
}
