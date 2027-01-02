//! 托盘语言子菜单：10 种语言自名 + 「跟随系统」，选中即切换并通知已打开的设置面板。
//!
//! 命令 ID 落在 20–30，与 `tray_menu.rs` 的 1–7 不冲突；切换只走 `i18n::apply` 一个入口，
//! 因此托盘与面板看到的状态天然一致。

use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n::{self, Choice, Lang};
use crate::platform as p;
use crate::ui;

/// `Lang::ALL` 下标偏移的语言项 ID 起点（20..=29）。
pub(super) const ID_LANG_BASE: usize = 20;
/// 「跟随系统」项 ID。
pub(super) const ID_LANG_SYSTEM: usize = 30;

/// 命令 ID → 语言选择；非语言项返回 `None`（纯函数，便于单测）。
pub(super) fn choice_for_id(id: usize) -> Option<Choice> {
    if id == ID_LANG_SYSTEM {
        return Some(Choice::System);
    }
    let slot = id.checked_sub(ID_LANG_BASE)?;
    Lang::ALL.get(slot).copied().map(Choice::Lang)
}

/// 往托盘主菜单挂「语言」子菜单：10 项自名（当前生效项打勾）+ 分隔线 + 跟随系统。
pub(super) fn append_language_menu(menu: HMENU) {
    let current = i18n::choice();
    let flags = |item: Choice| -> MENU_ITEM_FLAGS {
        if item == current {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        }
    };
    // SAFETY: 子菜单句柄由本函数创建、随即将 `append_to` 交给父菜单（由父菜单析构回收）；
    // 菜单项文本宽串都是本栈帧局部量，`AppendMenuW` 只拷贝不持有。
    unsafe {
        let Ok(sub) = CreatePopupMenu() else { return };
        for (slot, lang) in Lang::ALL.iter().enumerate() {
            let text = p::wide(lang.autonym());
            let _ = AppendMenuW(
                sub,
                flags(Choice::Lang(*lang)),
                ID_LANG_BASE + slot,
                PCWSTR(text.as_ptr()),
            );
        }
        let _ = AppendMenuW(sub, MF_SEPARATOR, 0, PCWSTR::null());
        let system = p::wide(i18n::t("lang_system"));
        let _ = AppendMenuW(
            sub,
            flags(Choice::System),
            ID_LANG_SYSTEM,
            PCWSTR(system.as_ptr()),
        );
        let title = p::wide(i18n::t("tray_menu_language"));
        let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, PCWSTR(title.as_ptr()));
    }
}

/// 语言项命令：命中的项切换语言并让已打开的面板原地换文案，返回是否已处理。
pub(super) fn dispatch(id: usize) -> bool {
    let Some(choice) = choice_for_id(id) else {
        return false;
    };
    // 重复点当前项直接短路：不写盘、不重绘（`apply` 本身也是幂等的）
    if i18n::choice() != choice {
        i18n::apply(choice);
        ui::refresh_language();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_ids_map_to_all_languages_and_system() {
        for (slot, lang) in Lang::ALL.iter().enumerate() {
            let id = ID_LANG_BASE + slot;
            assert_eq!(choice_for_id(id), Some(Choice::Lang(*lang)));
            // 与面板下拉同一套下标：0 = 跟随系统，i + 1 = Lang::ALL[i]
            assert_eq!(Choice::Lang(*lang).combo_index(), slot + 1);
        }
        assert_eq!(choice_for_id(ID_LANG_SYSTEM), Some(Choice::System));
        assert_eq!(choice_for_id(19), None, "菜单命令 1–7 不得被语言分支抢走");
        assert_eq!(choice_for_id(0), None);
        // 常量断言走局部变量，避免 clippy::assertions_on_constants（本门禁 -D warnings）
        let base = ID_LANG_BASE;
        let system = ID_LANG_SYSTEM;
        assert!(base > 7, "不能与托盘主菜单 1–7 撞号");
        // 语言项占 base..base+len，「跟随系统」紧接其后，再往后不再命中
        assert_eq!(system, base + Lang::ALL.len());
        assert_eq!(choice_for_id(system + 1), None);
    }
}
