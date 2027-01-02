//! 设置面板分组排版的「剩余高度均摊」计算（`ui_form_layout` 的辅助）。

use super::metrics::{GAP, GAP_FILL_MAX, PAD_Y};
use super::tabs::page_rows;
use super::Form;

impl Form {
    /// 当前页每行分组的最高高度，以及「内容比视口短」时可均摊给上下留白与组间距的额外像素。
    ///
    /// 上限 `GAP_FILL_MAX`：留白随窗口变高而增长，但不会把分组撑成稀疏列表。
    pub(super) fn row_fill(&self, view_h: i32) -> (Vec<i32>, i32) {
        let rows = page_rows(self.pane.tab_index);
        let heights: Vec<i32> = rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|&group| {
                        let (_, height) = self.rows.group_defs[group];
                        self.px(height)
                    })
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        if rows.is_empty() {
            return (heights, 0);
        }
        let gap = self.px(GAP);
        let base = self.px(PAD_Y) * 2 + heights.iter().sum::<i32>() + gap * (rows.len() as i32 - 1);
        let extra = if base >= view_h {
            0
        } else {
            ((view_h - base) / (rows.len() as i32 + 1)).clamp(0, self.px(GAP_FILL_MAX))
        };
        (heights, extra)
    }
}
