//! 设置面板的搜索框（T-88f 后半）：把 48 个设置项按文字过滤到「分组」粒度。
//!
//! 只过滤与跳页，不重建控件：命中的分组留在原页显示，未命中的分组连同其控件一起隐藏，
//! 滚动高度按剩下的分组重算（排版见 `ui_form_layout`）。纯判定函数都在这里，
//! 收集文字与跳页逻辑见 `ui_search_filter`，这样两者都不顶 G1 的 200 行。

use windows::core::w;
use windows::Win32::Foundation::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::widgets::child;
use super::{Form, ID_SEARCH, WS_EX_CLIENTEDGE_BIT, WS_TABSTOP_BIT};

/// 搜索框宽度上限（逻辑像素，底栏中间的空档再窄就按空档收缩）。
pub(super) const SEARCH_W: i32 = 300;
/// 搜索框高度（逻辑像素）。
pub(super) const SEARCH_H: i32 = 24;

/// 归一化查询串：去首尾空白并转小写；空串表示「不搜索」。
pub(super) fn normalize(raw: &str) -> Option<String> {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// 文本是否命中查询（两边都转小写再比，调用方即使漏了归一化也不会错判）；
/// `query` 为 `None`（未搜索）时一律命中。
pub(super) fn hit(text: &str, query: Option<&str>) -> bool {
    match query {
        None => true,
        Some(q) => text.to_lowercase().contains(&q.to_lowercase()),
    }
}

/// 每个分组是否保留：分组标题与组内任一控件的文字、说明命中即保留。
pub(super) fn keep_groups(texts: &[String], query: Option<&str>) -> Vec<bool> {
    texts.iter().map(|text| hit(text, query)).collect()
}

/// 按 `keep` 过滤一页的分组行：整行都没命中就丢掉该行，行内未命中的分组也去掉。
pub(super) fn filter_rows(rows: &[&[usize]], keep: &[bool]) -> Vec<Vec<usize>> {
    rows.iter()
        .filter_map(|row| {
            let kept: Vec<usize> = row
                .iter()
                .copied()
                .filter(|group| keep.get(*group).copied().unwrap_or(true))
                .collect();
            if kept.is_empty() {
                None
            } else {
                Some(kept)
            }
        })
        .collect()
}

/// 一页里是否有命中的分组。
pub(super) fn page_has_hit(rows: &[&[usize]], keep: &[bool]) -> bool {
    rows.iter()
        .flat_map(|row| row.iter())
        .any(|group| keep.get(*group).copied().unwrap_or(true))
}

impl Form {
    /// 在底栏「打开配置文件」与「保存并生效」之间的空档里建搜索框（位置见 `ui_form_layout`）。
    pub(super) fn create_search_box(&mut self, inst: HINSTANCE) {
        let hwnd = child(
            self.hwnd,
            w!("EDIT"),
            "",
            w32::ES_AUTOHSCROLL | WS_TABSTOP_BIT,
            WS_EX_CLIENTEDGE_BIT,
            ID_SEARCH,
            inst,
        );
        p::set_font(hwnd, self.metrics.font);
        self.pane.search = hwnd;
        self.sync_search_cue();
    }

    /// 空框里的灰色提示：`EM_SETCUEBANNER` 设一次，切语言时重设。
    pub(super) fn sync_search_cue(&self) {
        let mut buf = p::wide(i18n::t("search_placeholder"));
        w32::send(
            self.pane.search,
            w32::EM_SETCUEBANNER,
            1,
            buf.as_mut_ptr() as isize,
        );
    }

    /// 搜索框内容变化：归一化查询 → 必要时跳到第一个命中的页 → 重排当前页。
    pub(super) fn on_search_changed(&mut self) {
        self.pane.query = normalize(&p::window_text(self.pane.search));
        let keep = self.search_keep();
        let target = self.search_target_page(&keep);
        if target == self.pane.tab_index {
            self.layout();
        } else {
            self.select_tab(target);
        }
    }
}

#[cfg(test)]
#[path = "ui_search_tests.rs"]
mod tests;
