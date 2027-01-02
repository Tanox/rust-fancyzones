//! 设置面板的「排除的应用」：单列列表 + 添加/删除按钮（对应上游的「添加应用」列表）。
//!
//! 存盘仍是 `fancyzones_excluded_apps` 的 `\r` 分隔字符串，格式与旧的多行编辑框完全一致，
//! 所以旧配置、`--get` 的 `|` 输出与本体读取端都不用改。

use windows::core::w;
use windows::Win32::Foundation::*;

use crate::i18n;
use crate::platform as p;
use crate::w32::{self, LvColumnW, LvItemW};

use super::widgets::{child, insert_row};
use super::{
    Form, Placement, ID_ADD_EXCLUDED, ID_DEL_EXCLUDED, ID_EXCLUDED, WS_EX_CLIENTEDGE_BIT,
    WS_TABSTOP_BIT,
};

/// 列表单列宽度：单列排版下容器宽 596，留出竖直滚动条与边框。
const COL_APP_W: i32 = 560;
/// 列表高度与右侧两枚按钮的位置（逻辑像素，与 `GROUP_HEIGHTS[5]` 的内容高 115 对齐）。
const LIST_H: i32 = 88;
const BUTTON_X: i32 = 412;
const BUTTON_H: i32 = 28;

impl Form {
    pub(super) fn build_excluded(&mut self, inst: HINSTANCE) {
        let scroll = self.pane.scroll;

        let list = child(
            scroll,
            w!("SysListView32"),
            "",
            w32::LVS_REPORT | w32::LVS_SINGLESEL | w32::LVS_SHOWSELALWAYS | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_EXCLUDED,
            inst,
        );
        p::set_font(list, self.metrics.font);
        w32::send(
            list,
            w32::LVM_SETEXTENDEDLISTVIEWSTYLE,
            0,
            w32::LVS_EX_FULLROWSELECT as isize,
        );
        let mut header: Vec<u16> = i18n::t("col_app")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let column = LvColumnW {
            mask: w32::LVCF_TEXT | w32::LVCF_WIDTH | w32::LVCF_SUBITEM,
            cx: COL_APP_W,
            psz_text: header.as_mut_ptr(),
            i_sub_item: 0,
            ..Default::default()
        };
        w32::send(
            list,
            w32::LVM_INSERTCOLUMNW,
            0,
            &column as *const _ as isize,
        );
        self.inputs.excluded = list;
        self.rows.placements.push(Placement {
            hwnd: list,
            group: 5,
            x: 10,
            y: 22,
            w: 400,
            h: LIST_H,
            stretch: true,
        });

        let add = child(
            scroll,
            w!("BUTTON"),
            i18n::t("btn_add_app"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_ADD_EXCLUDED,
            inst,
        );
        p::set_font(add, self.metrics.font);
        self.collections.push_label("btn_add_app", add);
        self.controls.btn_add_excluded = add;
        self.rows.placements.push(Placement {
            hwnd: add,
            group: 5,
            x: BUTTON_X,
            y: 22,
            w: 120,
            h: BUTTON_H,
            stretch: false,
        });

        let del = child(
            scroll,
            w!("BUTTON"),
            i18n::t("btn_remove_app"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_DEL_EXCLUDED,
            inst,
        );
        p::set_font(del, self.metrics.font);
        self.collections.push_label("btn_remove_app", del);
        self.controls.btn_del_excluded = del;
        self.rows.placements.push(Placement {
            hwnd: del,
            group: 5,
            x: BUTTON_X,
            y: 56,
            w: 120,
            h: BUTTON_H,
            stretch: false,
        });

        self.fill_excluded();
    }

    /// 用 `Store` 里的 `fancyzones_excluded_apps` 重建整个列表。
    pub(super) fn fill_excluded(&mut self) {
        w32::send(self.inputs.excluded, w32::LVM_DELETEALLITEMS, 0, 0);
        for (index, name) in self.excluded_entries().iter().enumerate() {
            insert_row(self.inputs.excluded, index, &[name]);
        }
    }

    /// 列表当前内容（已去空行、保序）。
    pub(super) fn excluded_entries(&self) -> Vec<String> {
        parse_apps(&self.data.store.get_string("fancyzones_excluded_apps", ""))
    }

    /// 把界面上的列表写回 `Store`（`\r` 分隔，与旧格式一致）。
    pub(super) fn save_excluded(&mut self) {
        let count = w32::send(self.inputs.excluded, w32::LVM_GETITEMCOUNT, 0, 0).max(0) as usize;
        let mut names = Vec::with_capacity(count);
        for index in 0..count {
            if let Some(name) = row_text(self.inputs.excluded, index) {
                names.push(name);
            }
        }
        names.retain(|name| !name.trim().is_empty());
        self.data
            .store
            .set_string("fancyzones_excluded_apps", &join_apps(&names));
    }
}

/// 解析 `fancyzones_excluded_apps` 的值：`\r` 与 `\n` 都当分隔符，空行忽略、顺序保留。
pub(super) fn parse_apps(raw: &str) -> Vec<String> {
    raw.split(['\r', '\n'])
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
        .collect()
}

/// 序列化回 `\r` 分隔（与上游 `settings.json` 的写法一致，本体读取端不用改）。
pub(super) fn join_apps(names: &[String]) -> String {
    names.join("\r")
}

/// 读一行文字：`LVM_GETITEMTEXTW` 需要调用方提供缓冲区与长度。
pub(super) fn row_text(list: HWND, index: usize) -> Option<String> {
    let mut buf = [0u16; 260];
    let item = LvItemW {
        mask: w32::LVIF_TEXT,
        i_item: index as i32,
        i_sub_item: 0,
        psz_text: buf.as_mut_ptr(),
        cch_text_max: buf.len() as i32,
        ..Default::default()
    };
    let len = w32::send(
        list,
        w32::LVM_GETITEMTEXTW,
        index,
        &item as *const _ as isize,
    );
    if len <= 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}

#[cfg(test)]
#[path = "ui_form_excluded_tests.rs"]
mod tests;
