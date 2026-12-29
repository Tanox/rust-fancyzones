//! 设置面板布局计算：标签栏、按钮栏、分组框与各控件位置和滚动范围。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::metrics::{BAR_H, GAP, PAD_X, PAD_Y};
use super::tabs::{clamp_scroll, page_rows, TAB_BAR_H};
use super::Form;

impl Form {
    pub(super) fn layout(&mut self) {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rect);
        };
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let bar = self.px(BAR_H);
        let tab_h = self.px(TAB_BAR_H);
        let view_h = (height - bar - tab_h).max(0);
        self.view_h = view_h;
        self.layout_bars(width, bar, tab_h, view_h);
        self.layout_groups(width, view_h);
    }

    /// 顶部标签栏、滚动容器与底部按钮栏的位置。
    fn layout_bars(&mut self, width: i32, bar: i32, tab_h: i32, view_h: i32) {
        // 标签栏在顶部，滚动内容在标签栏下方，底部留给按钮栏。
        unsafe {
            let _ = SetWindowPos(
                self.tab,
                None,
                0,
                0,
                width,
                tab_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.scroll,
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
        unsafe {
            let _ = SetWindowPos(
                self.btn_close,
                None,
                width - pad - bw2,
                by,
                bw2,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.btn_save,
                None,
                width - pad - bw2 - self.px(8) - bw,
                by,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.btn_open,
                None,
                pad,
                by,
                bw,
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.btn_update,
                None,
                pad + bw + self.px(8),
                by,
                self.px(130),
                bh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    /// 只排当前标签页的分组并定位控件：同行的分组并排等宽，滚动高度与范围按当前页重算。
    fn layout_groups(&mut self, width: i32, view_h: i32) {
        let padx = self.px(PAD_X);
        let pady = self.px(PAD_Y);
        let gap = self.px(GAP);
        let content_w = (width - padx * 2).max(self.px(220));

        // 只排当前标签页的分组：其余分组的框与控件隐藏，滚动高度只按当前页算。
        let rows = page_rows(self.tab_index);
        let mut visible = vec![false; self.group_defs.len()];
        for &group in rows.iter().flat_map(|row| row.iter()) {
            visible[group] = true;
        }

        let mut group_tops = vec![0i32; self.group_defs.len()];
        let mut group_lefts = vec![0i32; self.group_defs.len()];
        let mut group_widths = vec![0i32; self.group_defs.len()];
        let mut group_heights = vec![0i32; self.group_defs.len()];
        let mut y = pady;
        for row in rows {
            let cols = row.len().max(1) as i32;
            let col_w = (content_w - gap * (cols - 1)) / cols;
            let mut row_h = 0;
            for (col, &group) in row.iter().enumerate() {
                let col = col as i32;
                let (_, height) = self.group_defs[group];
                group_heights[group] = self.px(height);
                group_tops[group] = y;
                group_lefts[group] = padx + col * (col_w + gap);
                // 最后一列吃掉整除余数，避免右侧留下缝隙
                group_widths[group] = if col == cols - 1 {
                    content_w - col * (col_w + gap)
                } else {
                    col_w
                };
                row_h = row_h.max(group_heights[group]);
            }
            y += row_h + gap;
        }
        self.content_h = if rows.is_empty() { 0 } else { y - gap + pady };

        // 切页 / 改尺寸 / DPI 缩放后内容高度会变，滚动位置必须按当前页可用范围钳制
        self.scroll_y = clamp_scroll(self.scroll_y, self.content_h, view_h);
        if let Some(slot) = self.tab_scroll.get_mut(self.tab_index) {
            *slot = self.scroll_y;
        }

        for (index, hwnd) in self.groups.iter().enumerate() {
            if !visible[index] {
                unsafe {
                    let _ = ShowWindow(*hwnd, SW_HIDE);
                }
                continue;
            }
            let top = group_tops[index] - self.scroll_y;
            unsafe {
                let _ = SetWindowPos(
                    *hwnd,
                    None,
                    group_lefts[index],
                    top,
                    group_widths[index],
                    group_heights[index],
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let _ = ShowWindow(*hwnd, SW_SHOW);
            }
        }

        for item in &self.placements {
            if !visible[item.group] {
                unsafe {
                    let _ = ShowWindow(item.hwnd, SW_HIDE);
                }
                continue;
            }
            let top = group_tops[item.group] - self.scroll_y + self.px(item.y);
            let x = group_lefts[item.group] + self.px(item.x);
            let w = if item.stretch {
                (group_widths[item.group] - self.px(item.x) * 2).max(0)
            } else {
                self.px(item.w)
            };
            let h = self.px(item.h);
            unsafe {
                let _ = SetWindowPos(item.hwnd, None, x, top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                let _ = ShowWindow(item.hwnd, SW_SHOW);
            }
        }

        self.sync_scroll(&visible);
    }
}
