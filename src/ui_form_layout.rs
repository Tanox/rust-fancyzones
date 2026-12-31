//! 设置面板布局计算：标签栏、按钮栏、分组框与各控件位置和滚动范围。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::metrics::{BAR_H, GAP, GAP_FILL_MAX, PAD_X, PAD_Y};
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
            //「检查更新」不再放在底栏：它是低频动作，已移到「关于」页卡片内，
            // 避免和主操作「保存并生效」同排误触（v2.0.128）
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

        // 第一遍只量每行高度，算出基础内容高度，供「剩余高度均摊」决定实际间距
        let mut row_heights: Vec<i32> = Vec::with_capacity(rows.len());
        for row in rows {
            let h = row
                .iter()
                .map(|&group| {
                    let (_, height) = self.group_defs[group];
                    self.px(height)
                })
                .max()
                .unwrap_or(0);
            row_heights.push(h);
        }
        let gaps = (rows.len() as i32 - 1).max(0);
        let base_content = if rows.is_empty() {
            0
        } else {
            pady * 2 + row_heights.iter().sum::<i32>() + gap * gaps
        };
        // 内容比视口短：把差值均摊进上下与分组之间（有上限），避免页底留大片死白
        let extra = if rows.is_empty() || base_content >= view_h {
            0
        } else {
            ((view_h - base_content) / (rows.len() as i32 + 1)).clamp(0, self.px(GAP_FILL_MAX))
        };
        let gap = gap + extra;

        let mut y = pady + extra;
        for (row, row_h) in rows.iter().zip(row_heights.iter().copied()) {
            let cols = row.len().max(1) as i32;
            let col_w = (content_w - gap * (cols - 1)) / cols;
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
