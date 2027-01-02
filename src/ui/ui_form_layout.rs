//! 设置面板布局计算：标签栏、按钮栏、分组框与各控件位置和滚动范围。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::metrics::{BAR_H, GAP, PAD_X, PAD_Y};
use super::tabs::{clamp_scroll, TAB_BAR_H};
use super::Form;

impl Form {
    pub(super) fn layout(&mut self) {
        let mut rect = RECT::default();
        // SAFETY: `rect` 是本帧栈变量出参，`self.hwnd` 在布局期间有效。
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rect);
        };
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let bar = self.px(BAR_H);
        let tab_h = self.px(TAB_BAR_H);
        let view_h = (height - bar - tab_h).max(0);
        self.pane.view_h = view_h;
        self.layout_bars(width, bar, tab_h, view_h);
        self.layout_groups(width, view_h);
    }

    /// 只排当前标签页的分组并定位控件：同行的分组并排等宽，滚动高度与范围按当前页重算。
    fn layout_groups(&mut self, width: i32, view_h: i32) {
        let padx = self.px(PAD_X);
        let pady = self.px(PAD_Y);
        let gap = self.px(GAP);
        let content_w = (width - padx * 2).max(self.px(220));

        // 只排当前标签页的分组：其余分组的框与控件隐藏，滚动高度只按当前页算。
        // 搜索框有内容时再按「命中」过一遍（见 `ui_search`），没命中的分组照样隐藏并让出高度。
        let keep = self.search_keep();
        let rows = self.search_rows(&keep);
        let mut visible = vec![false; self.rows.group_defs.len()];
        for &group in rows.iter().flat_map(|row| row.iter()) {
            visible[group] = true;
        }

        let mut group_tops = vec![0i32; self.rows.group_defs.len()];
        let mut group_lefts = vec![0i32; self.rows.group_defs.len()];
        let mut group_widths = vec![0i32; self.rows.group_defs.len()];
        let mut group_heights = vec![0i32; self.rows.group_defs.len()];

        // 第一遍只量每行高度，并决定「内容不足一屏」时均摊到留白与组间距的额外像素
        let (row_heights, extra) = self.row_fill(view_h, &rows);
        let gap = gap + extra;

        let mut y = pady + extra;
        for (row, row_h) in rows.iter().zip(row_heights.iter().copied()) {
            let cols = row.len().max(1) as i32;
            let col_w = (content_w - gap * (cols - 1)) / cols;
            for (col, &group) in row.iter().enumerate() {
                let col = col as i32;
                // 折叠的分组只占一条标题条的高度，组内控件稍后统一隐藏
                group_heights[group] = self.px(self.group_height_logical(group));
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
        self.pane.content_h = if rows.is_empty() { 0 } else { y - gap + pady };

        // 切页 / 改尺寸 / DPI 缩放后内容高度会变，滚动位置必须按当前页可用范围钳制
        self.pane.scroll_y = clamp_scroll(self.pane.scroll_y, self.pane.content_h, view_h);
        if let Some(slot) = self.pane.tab_scroll.get_mut(self.pane.tab_index) {
            *slot = self.pane.scroll_y;
        }

        for (index, hwnd) in self.rows.groups.iter().enumerate() {
            if !visible[index] {
                // SAFETY: 隐藏分组框；句柄来自 `self.rows.groups`，属于本窗口的子控件。
                unsafe {
                    let _ = ShowWindow(*hwnd, SW_HIDE);
                }
                continue;
            }
            let top = group_tops[index] - self.pane.scroll_y;
            // SAFETY: 分组框滚动定位；`top` 已按滚动偏移算好，`SetWindowPos` 只搬位置。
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

        for item in &self.rows.placements {
            // 分组收起时组内控件一并隐藏，只留标题条
            if !visible[item.group] || self.group_collapsed(item.group) {
                // SAFETY: 隐藏不可见分组里的控件，句柄来自 `self.rows.placements`。
                unsafe {
                    let _ = ShowWindow(item.hwnd, SW_HIDE);
                }
                continue;
            }
            let top = group_tops[item.group] - self.pane.scroll_y + self.px(item.y);
            let x = group_lefts[item.group] + self.px(item.x);
            let w = if item.stretch {
                (group_widths[item.group] - self.px(item.x) * 2).max(0)
            } else {
                self.px(item.w)
            };
            let h = self.px(item.h);
            // SAFETY: 控件滚入可视区后定位并显示；`SWP_NOZORDER|SWP_NOACTIVATE` 保证不抢焦点。
            unsafe {
                let _ = SetWindowPos(item.hwnd, None, x, top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                let _ = ShowWindow(item.hwnd, SW_SHOW);
            }
        }

        self.sync_scroll(&visible);
    }
}
