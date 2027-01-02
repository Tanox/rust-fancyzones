//! 设置面板的顶部标签栏、滚动容器与底部按钮栏（含搜索框）定位。
//! 从 `ui_form_layout` 拆出，避免该文件顶到 G1 的 200 行。

use windows::Win32::UI::WindowsAndMessaging::*;

use super::search;
use super::Form;

impl Form {
    /// 顶部标签栏、滚动容器与底部按钮栏的位置。
    pub(super) fn layout_bars(&mut self, width: i32, bar: i32, tab_h: i32, view_h: i32) {
        // 标签栏在顶部，滚动内容在标签栏下方，底部留给按钮栏。
        // SAFETY: 只定位子控件，句柄由 `Form` 持有；`SetWindowPos` 失败被忽略。
        unsafe {
            let _ = SetWindowPos(
                self.pane.tab,
                None,
                0,
                0,
                width,
                tab_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.pane.scroll,
                None,
                0,
                tab_h,
                width,
                view_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }

        let pad = self.px(10);
        let bw = self.px(110);
        let bw2 = self.px(80);
        let bh = self.px(30);
        let by = tab_h + view_h + (bar - bh) / 2;
        // 搜索框夹在「打开配置文件」与「保存并生效」之间：宽度取剩余空档，上限 `SEARCH_W`
        let search_h = self.px(search::SEARCH_H);
        let open_right = pad + bw;
        let save_left = width - pad - bw2 - self.px(8) - bw;
        let search_w = (save_left - open_right - self.px(24))
            .min(self.px(search::SEARCH_W))
            .max(0);
        // SAFETY: 同上，底部按钮栏与搜索框定位。
        unsafe {
            let _ = SetWindowPos(
                self.pane.search,
                None,
                open_right + self.px(12),
                by + (bh - search_h) / 2,
                search_w,
                search_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.controls.btn_close,
                None,
                width - pad - bw2,
                by,
                bw2,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.controls.btn_save,
                None,
                width - pad - bw2 - self.px(8) - bw,
                by,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.controls.btn_open,
                None,
                pad,
                by,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            //「检查更新」不再放在底栏：它是低频动作，已移到「关于」页卡片内，
            // 避免和主操作「保存并生效」同排误触（v2.0.128）
        }
    }
}
