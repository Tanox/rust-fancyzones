//! 设置面板命令与通知处理：按钮/控件事件分发、标签页切换与列表自定义绘制。

use windows::Win32::Foundation::*;
use windows::Win32::UI::Controls::NMHDR;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::store;
use crate::w32::{self, NmLvCustomDraw};

use super::super::{
    toggle, Form, ID_ADD_EXCLUDED, ID_APPLY_LAYOUT, ID_AUTOSTART_TOGGLE, ID_CHECK_UPDATE, ID_CLOSE,
    ID_COLOR, ID_COLOR_BASE, ID_COMBO_BASE, ID_DEL_EXCLUDED, ID_EXPORT_BACKUP, ID_INT_BASE,
    ID_LANG_COMBO, ID_OPEN_BACKUP_DIR, ID_OPEN_CFG, ID_OPEN_HOME, ID_OPEN_LICENSE,
    ID_RESTORE_BACKUP, ID_SAVE, ID_SEARCH, ID_TOGGLE_BASE,
};

/// # Safety
///
/// 只在主窗体的 `WM_COMMAND` 分支调用：`form` 是该窗口 `GWLP_USERDATA` 指向的窗体
/// （独占借用），`wparam` 必须是系统给出的命令消息字（低 16 位 id、高 16 位通知码）。
pub(super) unsafe fn handle_command(form: &mut Form, hwnd: HWND, wparam: WPARAM) -> LRESULT {
    let id = wparam.0 & 0xFFFF;
    let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
    match id {
        ID_SAVE => {
            let _ = form.save();
        }
        ID_CLOSE => {
            SendMessageW(hwnd, WM_CLOSE, Some(WPARAM(0)), Some(LPARAM(0)));
        }
        ID_CHECK_UPDATE => crate::update_ui::request_check(false),
        ID_OPEN_HOME => {
            let _ = p::shell_open("https://github.com/sutchan/rust-fancyzones", None);
        }
        ID_OPEN_LICENSE => {
            let file = format!("{}\\LICENSE", p::exe_dir());
            if std::path::Path::new(&file).exists() {
                p::shell_open(&file, None);
            }
        }
        ID_OPEN_CFG => {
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
        }
        ID_ADD_EXCLUDED if code == w32::BN_CLICKED => form.add_excluded_app(),
        ID_SEARCH if code == w32::EN_CHANGE => form.on_search_changed(),
        ID_DEL_EXCLUDED if code == w32::BN_CLICKED => form.remove_selected_excluded(),
        ID_EXPORT_BACKUP if code == w32::BN_CLICKED => form.export_backup(),
        ID_RESTORE_BACKUP if code == w32::BN_CLICKED => form.restore_backup(),
        ID_OPEN_BACKUP_DIR if code == w32::BN_CLICKED => form.open_backup_dir(),
        ID_COLOR => form.pick_color(),
        ID_APPLY_LAYOUT => form.apply_selected_layout(),
        // 语言下拉必须排在 `ID_COMBO_BASE` 区间分支之前：它刻意不在区间内，
        // 但顺序上先命中更保险；切换语言不置 `dirty`（不是 `settings.json` 的键）
        ID_LANG_COMBO if code == w32::CBN_SELCHANGE => form.on_language_changed(),
        x if x >= ID_COLOR_BASE
            && x < ID_COLOR_BASE + form.collections.colors.len()
            && code == w32::BN_CLICKED =>
        {
            form.pick_color_at(x - ID_COLOR_BASE);
        }
        x if x >= ID_INT_BASE
            && x < ID_INT_BASE + form.collections.ints.len()
            && code == w32::EN_KILLFOCUS =>
        {
            // 上游用 NumericUpDown，非法值进不去；这里失焦即纠正并写回
            form.coerce_int_field(x - ID_INT_BASE);
        }
        x if x >= ID_INT_BASE
            && x < ID_INT_BASE + form.collections.ints.len()
            && code == w32::EN_CHANGE =>
        {
            form.data.dirty = true;
        }
        x if x >= ID_COMBO_BASE
            && x < ID_COMBO_BASE + form.collections.combos.len()
            && code == w32::CBN_SELCHANGE =>
        {
            form.data.dirty = true;
        }
        x if (x == ID_AUTOSTART_TOGGLE
            || (x >= ID_TOGGLE_BASE && x < ID_TOGGLE_BASE + form.collections.toggles.len()))
            && code == w32::BN_CLICKED =>
        {
            // 自绘开关自己翻转状态（系统不认识 BS_OWNERDRAW 的选中态）
            let control = if x == ID_AUTOSTART_TOGGLE {
                form.controls.autostart_box
            } else {
                form.collections.toggles[x - ID_TOGGLE_BASE].1
            };
            toggle::click(control);
            form.data.dirty = true;
        }
        _ => {}
    }
    LRESULT(0)
}

/// # Safety
///
/// 只在主窗体的 `WM_NOTIFY` 分支调用：`lparam` 必须是系统给出的 `NMHDR` 指针
/// （本函数立刻解引用首字段判来源），`form` 独占借用。
pub(super) unsafe fn handle_notify(form: &mut Form, lparam: LPARAM) -> LRESULT {
    let header = &*(lparam.0 as *const NMHDR);
    if header.hwndFrom == form.pane.tab {
        if header.code == w32::TCN_SELCHANGE {
            let index = w32::send(form.pane.tab, w32::TCM_GETCURSEL, 0, 0);
            if index >= 0 {
                form.select_tab(index as usize);
            }
        }
        return LRESULT(0);
    }
    if header.hwndFrom == form.inputs.list {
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
                if form.collections.gray.get(index).copied().unwrap_or(false) {
                    draw.clr_text = 0x0080_8080;
                    return LRESULT(w32::CDRF_NEWFONT);
                }
            }
        }
    }
    LRESULT(0)
}
