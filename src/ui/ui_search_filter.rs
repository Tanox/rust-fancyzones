//! 搜索的落地侧：收集各分组的可搜文字、算保留表、决定跳到哪一页。
//! 判定函数在 `ui_search`，这里只碰 `Form` 的数据。

use windows::Win32::UI::WindowsAndMessaging::GetDlgCtrlID;

use crate::i18n;
use crate::platform as p;

use super::search::{filter_rows, keep_groups, page_has_hit};
use super::tabs;
use super::{toggle, Form};

impl Form {
    /// 每个分组用于搜索的文字：分组标题 + 组内每个控件的窗口文字。
    /// 开关的行内说明不写进窗口文字，按控件 id 从词条表补一份（否则搜说明文字搜不到）。
    pub(super) fn search_texts(&self) -> Vec<String> {
        let mut texts: Vec<String> = self
            .rows
            .group_defs
            .iter()
            .map(|(title, _)| (*title).to_string())
            .collect();
        for item in &self.rows.placements {
            let Some(text) = texts.get_mut(item.group) else {
                continue;
            };
            text.push('\n');
            text.push_str(&p::window_text(item.hwnd));
            // SAFETY: `item.hwnd` 是本窗体建出来的子控件句柄，只读它的控件 id。
            let ctrl = unsafe { GetDlgCtrlID(item.hwnd) };
            if let Some(key) = toggle::keys::desc_key(ctrl) {
                text.push('\n');
                text.push_str(i18n::t(key));
            }
        }
        texts
    }

    /// 当前查询下的分组保留表。未搜索、或一条都没命中时全保留——空结果不把面板刷成白板。
    pub(super) fn search_keep(&self) -> Vec<bool> {
        let all = self.rows.group_defs.len();
        let query = self.pane.query.as_deref();
        if query.is_none() {
            return vec![true; all];
        }
        let keep = keep_groups(&self.search_texts(), query);
        if keep.iter().any(|kept| *kept) {
            keep
        } else {
            vec![true; all]
        }
    }

    /// 当前页要排的分组行：未搜索时与原定义完全一致。
    pub(super) fn search_rows(&self, keep: &[bool]) -> Vec<Vec<usize>> {
        filter_rows(tabs::page_rows(self.pane.tab_index), keep)
    }

    /// 搜索要停在哪一页：当前页有命中就不动，否则取第一个有命中的页，全无命中留在原页。
    pub(super) fn search_target_page(&self, keep: &[bool]) -> usize {
        if self.pane.query.is_none() {
            return self.pane.tab_index;
        }
        if page_has_hit(tabs::page_rows(self.pane.tab_index), keep) {
            return self.pane.tab_index;
        }
        (0..tabs::PAGES.len())
            .find(|page| page_has_hit(tabs::page_rows(*page), keep))
            .unwrap_or(self.pane.tab_index)
    }
}
