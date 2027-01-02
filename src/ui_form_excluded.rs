//! 设置面板的「排除应用」多行输入区（与布局应用区分文件，各自不超 G1 的 200 行）。

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::w32;

use super::widgets::child;
use super::{Form, Placement, ID_EDIT, WS_EX_CLIENTEDGE_BIT, WS_TABSTOP_BIT, WS_VSCROLL_BIT};

impl Form {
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
        let apps = self.data.store.get_string("fancyzones_excluded_apps", "");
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
        self.rows.placements.push(Placement {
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
