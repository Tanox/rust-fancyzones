//! 设置面板「常规」页的「界面语言」分组：下拉构建、选中即时生效与托盘联动刷新。
//!
//! 语言不是 `settings.json` 的键：切换只写 `language.json` 并立即改运行时语言，
//! 不置 `dirty`、不动控件值，因此未保存的改动全都在。

use windows::core::w;

use crate::i18n::{self, Choice, Lang};
use crate::platform as p;
use crate::w32;

use super::widgets::{child, hinst};
use super::{Form, Placement, ID_LANG_COMBO, WS_TABSTOP_BIT, WS_VSCROLL_BIT};

/// 语言项（不含「跟随系统」）数量，与 `Lang::ALL` 单一数据源同步。
pub(super) const LANG_COUNT: usize = Lang::ALL.len();
/// 下拉项总数 = 「跟随系统」+ 语言项。
pub(super) const LANG_ITEMS: usize = LANG_COUNT + 1;
/// 下拉展开宽度（逻辑像素）：容纳「Português」「Español」等长自名。
const DROPPED_W: i32 = 240;
/// 下拉列表总高度（逻辑像素）：11 项全部可见，不出现滚动条。
const DROP_H: i32 = 264;

/// 下拉第 `index` 项的文字：0 = 「跟随系统」，其余为 `Lang::ALL[i - 1]` 的自名（不随语言翻译）。
pub(super) fn item_text(index: usize) -> &'static str {
    match index {
        0 => i18n::t("lang_system"),
        _ => match Lang::ALL.get(index - 1) {
            Some(lang) => lang.autonym(),
            None => "",
        },
    }
}

impl Form {
    /// 创建语言下拉并挂进「界面语言」分组（`group` 为分组下标，`y` 为组内纵坐标）。
    pub(super) fn build_language_row(&mut self, group: usize, y: i32) {
        let inst = hinst();
        let hwnd = child(
            self.pane.scroll,
            w!("COMBOBOX"),
            "",
            w32::CBS_DROPDOWNLIST | WS_VSCROLL_BIT | WS_TABSTOP_BIT,
            0,
            ID_LANG_COMBO,
            inst,
        );
        p::set_font(hwnd, self.metrics.font);
        w32::send(
            hwnd,
            w32::CB_SETDROPPEDWIDTH,
            self.px(DROPPED_W) as usize,
            0,
        );
        for index in 0..LANG_ITEMS {
            let text = p::wide(item_text(index));
            w32::send(hwnd, w32::CB_ADDSTRING, 0, text.as_ptr() as isize);
        }
        self.inputs.lang_combo = hwnd;
        self.sync_language_combo();
        self.rows.placements.push(Placement {
            hwnd,
            group,
            x: 14,
            y,
            w: DROPPED_W,
            h: DROP_H,
            stretch: false,
        });
    }

    /// 按 `i18n::choice()` 回写选中项（env 强制覆盖时回到 env 语言项）。
    pub(super) fn sync_language_combo(&mut self) {
        if self.inputs.lang_combo.0.is_null() {
            return;
        }
        let index = i18n::choice().combo_index();
        w32::send(self.inputs.lang_combo, w32::CB_SETCURSEL, index, 0);
    }

    /// 下拉选中变化：写偏好 + 立即切换运行时语言 + 原地换全部文案（不动 `dirty`）。
    pub(super) fn on_language_changed(&mut self) {
        let selected = w32::send(self.inputs.lang_combo, w32::CB_GETCURSEL, 0, 0);
        if selected >= 0 {
            let choice = Choice::from_combo_index(selected as usize);
            let _ = i18n::apply(choice);
        }
        // env 存在时 apply 会被 env 覆盖：回写一次让下拉停在真正生效的语言上
        self.sync_language_combo();
        self.retranslate();
    }
}

/// 托盘切换语言后让已打开的面板原地换文案；面板没开时什么也不做。
pub fn refresh_language() {
    if let Some(hwnd) = super::SETTINGS_HWND.get() {
        w32::post(hwnd, super::WM_RETRANSLATE, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_items_cover_system_and_every_language() {
        assert_eq!(LANG_ITEMS, 11);
        assert_eq!(LANG_COUNT, 10);
        // 第 0 项是「跟随系统」词条，其余是自名（不随界面语言变化）
        assert_eq!(item_text(0), i18n::lookup(i18n::lang(), "lang_system"));
        for (slot, lang) in Lang::ALL.iter().enumerate() {
            assert_eq!(item_text(slot + 1), lang.autonym());
            // 下拉下标 → 选择 → 下拉下标 往返一致
            let choice = Choice::from_combo_index(slot + 1);
            assert_eq!(choice, Choice::Lang(*lang));
            assert_eq!(choice.combo_index(), slot + 1);
        }
        assert_eq!(item_text(LANG_ITEMS), "");
        assert_eq!(Choice::from_combo_index(0), Choice::System);
        assert_eq!(Choice::System.combo_index(), 0);
    }
}
