//! 设置面板的布局应用区与排除应用输入区。

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::layouts;
use crate::platform as p;
use crate::w32::{self, LvColumnW};

use super::widgets::child;
use super::{
    Form, Placement, ID_APPLY_LAYOUT, ID_EDIT, ID_LIST, ID_MONITOR, WS_EX_CLIENTEDGE_BIT,
    WS_TABSTOP_BIT, WS_VSCROLL_BIT,
};

/// 下拉框创建高度（逻辑像素）：给足展开列表高度，压成一行高会让下拉只剩一项可见。
const COMBO_DROP_H: i32 = 200;

impl Form {
    pub(super) fn build_layout_pane(&mut self, inst: HINSTANCE) {
        let scroll = self.pane.scroll;

        // 布局列表
        let list = child(
            scroll,
            w!("SysListView32"),
            "",
            w32::LVS_REPORT | w32::LVS_SINGLESEL | w32::LVS_SHOWSELALWAYS | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_LIST,
            inst,
        );
        p::set_font(list, self.metrics.font);
        w32::send(
            list,
            w32::LVM_SETEXTENDEDLISTVIEWSTYLE,
            0,
            w32::LVS_EX_FULLROWSELECT as isize,
        );
        self.inputs.list = list;
        self.placements.push(Placement {
            hwnd: list,
            group: 4,
            x: 10,
            y: 22,
            w: 400,
            h: 160,
            stretch: true,
        });

        // 列宽按单列排版后的列表宽度（596）重算，合计 580 留出竖直滚动条与边框
        for (index, (title, width)) in [
            (i18n::t("col_layout"), 220),
            (i18n::t("col_structure"), 140),
            (i18n::t("col_monitors"), 220),
        ]
        .iter()
        .enumerate()
        {
            let mut header: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
            let column = LvColumnW {
                mask: w32::LVCF_TEXT | w32::LVCF_WIDTH | w32::LVCF_SUBITEM,
                cx: *width,
                psz_text: header.as_mut_ptr(),
                i_sub_item: index as i32,
                ..Default::default()
            };
            w32::send(
                list,
                w32::LVM_INSERTCOLUMNW,
                index,
                &column as *const _ as isize,
            );
        }

        self.layout_list = layouts::list_views();
        self.monitors = crate::layout_apply::current_monitors();
        self.refresh_layout_rows();

        // 布局切换：选布局 + 选显示器 -> 写 applied-layouts.json
        let monitor_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_target_monitor"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(monitor_label, self.metrics.font);
        self.labels.push(("label_target_monitor", monitor_label));
        self.placements.push(Placement {
            hwnd: monitor_label,
            group: 4,
            x: 10,
            y: 208,
            w: 80,
            h: 20,
            stretch: false,
        });

        // 显示器选择用下拉而不是常开的列表框：3 行列表框看起来像没关上的下拉，
        // 也让「套用到所选显示器」按钮失去同行对齐（v2.0.128）
        let monitor_list = child(
            scroll,
            w!("COMBOBOX"),
            "",
            w32::CBS_DROPDOWNLIST | WS_VSCROLL_BIT | WS_TABSTOP_BIT,
            0,
            ID_MONITOR,
            inst,
        );
        p::set_font(monitor_list, self.metrics.font);
        if self.monitors.is_empty() {
            let text = p::wide(i18n::t("no_monitor"));
            w32::send(monitor_list, w32::CB_ADDSTRING, 0, text.as_ptr() as isize);
        } else {
            for monitor in &self.monitors {
                let text = p::wide(&monitor.label());
                w32::send(monitor_list, w32::CB_ADDSTRING, 0, text.as_ptr() as isize);
            }
            w32::send(monitor_list, w32::CB_SETCURSEL, 0, 0);
        }
        self.inputs.monitor_list = monitor_list;
        self.placements.push(Placement {
            hwnd: monitor_list,
            group: 4,
            x: 92,
            y: 204,
            w: 300,
            h: COMBO_DROP_H,
            stretch: false,
        });

        let apply_button = child(
            scroll,
            w!("BUTTON"),
            i18n::t("btn_apply_layout"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_APPLY_LAYOUT,
            inst,
        );
        p::set_font(apply_button, self.metrics.font);
        self.labels.push(("btn_apply_layout", apply_button));
        self.btn_apply = apply_button;
        self.placements.push(Placement {
            hwnd: apply_button,
            group: 4,
            x: 404,
            y: 204,
            w: 140,
            h: 28,
            stretch: false,
        });
    }

    pub(super) fn build_excluded(&mut self, inst: HINSTANCE) {
        let scroll = self.pane.scroll;

        // 排除应用（多行 TextBox 只认 \r\n）
        let edit = child(
            scroll,
            w!("EDIT"),
            "",
            w32::ES_MULTILINE
                | w32::ES_AUTOVSCROLL
                | w32::ES_WANTRETURN
                | WS_VSCROLL_BIT
                | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_EDIT,
            inst,
        );
        p::set_font(edit, self.metrics.mono);
        let apps = self.store.get_string("fancyzones_excluded_apps", "");
        let text = apps
            .split(['\r', '\n'])
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\r\n");
        let text_w = p::wide(&text);
        unsafe {
            let _ = SetWindowTextW(edit, PCWSTR(text_w.as_ptr())); // SAFETY: `text_w` 活到返回，`edit` 是子控件。
        };
        self.inputs.edit = edit;
        self.placements.push(Placement {
            hwnd: edit,
            group: 5,
            x: 10,
            y: 22,
            w: 400,
            h: 120,
            stretch: true,
        });
    }
}
