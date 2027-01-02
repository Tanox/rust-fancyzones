//! 设置面板「原地换文案」：只刷新文字、不重建控件、不动几何与控件值。
//!
//! 这样既保住未保存的改动（开关/热键/颜色/输入框一个字节都不碰），也不丢焦点、
//! 不改 Tab 顺序、不引起滚动位置跳动。逐项清单见架构文档 §1.7 的 20 类控件。

use crate::i18n;
use crate::platform as p;
use crate::platform::set_text;
use crate::w32::{self, LvColumnW};

use super::{about, combo, tabs, Form};

impl Form {
    /// 按当前界面语言刷新全部文案（窗口标题、分组框、页签、按钮/标签、开关、下拉、
    /// 列表列头与空态、关于卡片与 tooltip）。
    pub(super) fn retranslate(&mut self) {
        set_text(self.hwnd, i18n::t("app_title"));
        self.retranslate_groups();
        self.retranslate_tabs();
        self.retranslate_labels();
        self.retranslate_toggles();
        self.retranslate_combos();
        self.sync_language_combo();
        // 搜索框的灰色提示是 `EM_SETCUEBANNER` 设的，不在 `labels` 注册表里
        self.sync_search_cue();
        self.retranslate_lists();
        if let Some(card) = self.rows.groups.get(about::GROUP) {
            about::retranslate(*card);
        }
        self.rebuild_tooltips();
    }

    /// 分组框标题：关于页那格是自绘卡片（由 `about::retranslate` 处理），跳过。
    fn retranslate_groups(&mut self) {
        for (index, hwnd) in self.rows.groups.iter().enumerate() {
            if index == about::GROUP {
                continue;
            }
            if let Some((key, _)) = self.rows.group_defs.get(index) {
                set_text(*hwnd, i18n::t(key));
            }
        }
    }

    /// 页签标题：`TCM_SETITEMW` 原地换文本，不删插条目、不改选中页。
    fn retranslate_tabs(&mut self) {
        for (index, page) in tabs::PAGES.iter().enumerate() {
            let mut buf = p::wide(i18n::t(page.title));
            let item = w32::TabItemW {
                mask: w32::TCIF_TEXT,
                psz_text: buf.as_mut_ptr(),
                cch_text_max: buf.len() as i32,
                ..Default::default()
            };
            w32::send(
                self.pane.tab,
                w32::TCM_SETITEMW,
                index,
                &item as *const _ as isize,
            );
        }
    }

    /// 通过 `labels` 注册表刷新的静态文本与按钮（4 个底部按钮、颜色/整数行标签、
    /// 外观区、热键区、布局区、关于页按钮、备份区）。
    fn retranslate_labels(&mut self) {
        for (key, hwnd) in &self.collections.labels {
            set_text(*hwnd, i18n::t(key));
        }
    }

    /// 自绘开关的标题即控件文字；行内说明由 `ui_toggle` 绘制时现取 `i18n::t`，只须重绘。
    fn retranslate_toggles(&mut self) {
        for (key, hwnd) in &self.collections.toggles {
            set_text(*hwnd, i18n::t(key));
            w32::invalidate(*hwnd);
        }
        if !self.controls.autostart_box.0.is_null() {
            set_text(self.controls.autostart_box, i18n::t("tray_menu_autostart"));
            w32::invalidate(self.controls.autostart_box);
        }
    }

    /// 两个枚举下拉：记下当前下标 → 用新语言重填 → 原样选回同一项。
    fn retranslate_combos(&mut self) {
        for (key, hwnd) in &self.collections.combos {
            let opts = combo::options_for(key).unwrap_or(&[]);
            if opts.is_empty() {
                continue;
            }
            let current = w32::send(*hwnd, w32::CB_GETCURSEL, 0, 0);
            let index = if current < 0 {
                0
            } else {
                (current as usize).min(opts.len() - 1)
            };
            combo::fill(*hwnd, opts, index);
        }
    }

    /// 列表类：布局列表列头与空态行、监视器列表的「无显示器」占位项。
    fn retranslate_lists(&mut self) {
        for (index, key) in ["col_layout", "col_structure", "col_monitors"]
            .iter()
            .enumerate()
        {
            let mut buf = p::wide(i18n::t(key));
            let column = LvColumnW {
                mask: w32::LVCF_TEXT | w32::LVCF_SUBITEM,
                psz_text: buf.as_mut_ptr(),
                cch_text_max: buf.len() as i32,
                i_sub_item: index as i32,
                ..Default::default()
            };
            w32::send(
                self.inputs.list,
                w32::LVM_SETCOLUMNW,
                index,
                &column as *const _ as isize,
            );
        }
        self.retranslate_excluded_column();
        // 空态行由 `refresh_layout_rows` 现取 `no_custom_layout`；有布局时是数据，不动
        if self.collections.layout_list.is_empty() {
            self.refresh_layout_rows();
        }
        // 监视器列表非空时是显示器名（不译），只有空态占位项需要换文案
        if self.collections.monitors.is_empty() && !self.inputs.monitor_list.0.is_null() {
            w32::send(self.inputs.monitor_list, w32::CB_RESETCONTENT, 0, 0);
            let text = p::wide(i18n::t("no_monitor"));
            w32::send(
                self.inputs.monitor_list,
                w32::CB_ADDSTRING,
                0,
                text.as_ptr() as isize,
            );
        }
    }

    /// 排除应用列表只有一列：列头跟着语言换，列表内容（进程名）不译。
    fn retranslate_excluded_column(&mut self) {
        if self.inputs.excluded.0.is_null() {
            return;
        }
        let mut buf = p::wide(i18n::t("col_app"));
        let column = LvColumnW {
            mask: w32::LVCF_TEXT | w32::LVCF_SUBITEM,
            psz_text: buf.as_mut_ptr(),
            cch_text_max: buf.len() as i32,
            i_sub_item: 0,
            ..Default::default()
        };
        w32::send(
            self.inputs.excluded,
            w32::LVM_SETCOLUMNW,
            0,
            &column as *const _ as isize,
        );
    }
}
