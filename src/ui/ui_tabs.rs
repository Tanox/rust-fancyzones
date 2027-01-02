//! 设置面板标签页：页签分组、页签控件创建与切换。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::widgets::child;
use super::Form;

/// 一个标签页：标题词条 + 竖排分组行；每行可并排放多个分组下标（下标对应 `group_defs` 顺序）。
pub(super) struct PageDef {
    pub title: &'static str,
    pub rows: &'static [&'static [usize]],
}

/// 自 v2.0.128 起每行只放一个分组：单列排版让开关说明占满整行宽度、放得下两行文字，
/// 不再被半个列宽压成省略号。并排双列的旧定义已随之删除。
const ROW_DRAG: &[usize] = &[0];
const ROW_WINDOW: &[usize] = &[1];
const ROW_STARTUP: &[usize] = &[9];
const ROW_LANGUAGE: &[usize] = &[12];
const ROW_SWITCH: &[usize] = &[2];
const ROW_LAYOUT: &[usize] = &[4];
const ROW_APPEARANCE: &[usize] = &[3];
const ROW_LABEL: &[usize] = &[6];
const ROW_HOTKEY: &[usize] = &[8];
const ROW_EXCLUDED: &[usize] = &[5];
const ROW_MISC: &[usize] = &[7];
const ROW_ABOUT: &[usize] = &[10];
const ROW_BACKUP: &[usize] = &[11];

/// 六个标签页（每页单列分组）：常规 / 布局 / 外观 / 高级 / 关于 / 备份。
/// 「备份与恢复」自 v2.0.176 起独立成页：挤在关于页会把卡片与按钮压成两屏。
pub(super) const PAGES: [PageDef; 6] = [
    PageDef {
        title: "tab_general",
        rows: &[ROW_DRAG, ROW_WINDOW, ROW_STARTUP, ROW_LANGUAGE],
    },
    PageDef {
        title: "tab_layouts",
        rows: &[ROW_SWITCH, ROW_LAYOUT],
    },
    PageDef {
        title: "tab_appearance",
        rows: &[ROW_APPEARANCE, ROW_LABEL],
    },
    PageDef {
        title: "tab_advanced",
        rows: &[ROW_HOTKEY, ROW_EXCLUDED, ROW_MISC],
    },
    PageDef {
        title: "tab_about",
        rows: &[ROW_ABOUT],
    },
    PageDef {
        title: "tab_backup",
        rows: &[ROW_BACKUP],
    },
];

/// 标签栏高度（逻辑像素，按 DPI 缩放）。
pub(super) const TAB_BAR_H: i32 = 32;

/// 取某页的分组行定义。
pub(super) fn page_rows(page: usize) -> &'static [&'static [usize]] {
    PAGES.get(page).map(|def| def.rows).unwrap_or(&[])
}

/// 把滚动偏移钳制在当前页可用范围内（实现见 `w32::clamp_scroll`，与编辑器卡片列表共用）。
pub(super) use crate::w32::clamp_scroll;

/// 按 DPI 比例换算滚动偏移。
fn scale_scroll(value: i32, old_dpi: u32, new_dpi: u32) -> i32 {
    if old_dpi == 0 || old_dpi == new_dpi {
        return value.max(0);
    }
    let scaled = i64::from(value) * i64::from(new_dpi) / i64::from(old_dpi);
    scaled.clamp(0, i64::from(i32::MAX)) as i32
}

impl Form {
    /// 创建页签控件并插入各页标题。
    pub(super) fn create_tab_control(&mut self, inst: HINSTANCE) {
        let tab = child(
            self.hwnd,
            w!("SysTabControl32"),
            "",
            super::WS_TABSTOP_BIT,
            0,
            0,
            inst,
        );
        p::set_font(tab, self.metrics.font);
        for (index, page) in PAGES.iter().enumerate() {
            let title = i18n::t(page.title);
            let mut buf: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
            let item = w32::TabItemW {
                mask: w32::TCIF_TEXT,
                psz_text: buf.as_mut_ptr(),
                cch_text_max: buf.len() as i32,
                ..Default::default()
            };
            w32::send(tab, w32::TCM_INSERTITEM, index, &item as *const _ as isize);
        }
        self.pane.tab = tab;
    }

    /// 切换到指定标签页：记住旧页滚动位置，按新页内容重排（`layout` 内会按新页高度钳制）。
    pub(super) fn select_tab(&mut self, index: usize) {
        if index >= PAGES.len() || index == self.pane.tab_index {
            return;
        }
        self.pane.tab_scroll[self.pane.tab_index] = self.pane.scroll_y;
        self.pane.tab_index = index;
        self.pane.scroll_y = self.pane.tab_scroll[index];
        self.layout();
        // SAFETY: `self.pane.tab` 是面板里的页签控件句柄，活着但不一定可见；
        // `SetFocus` 只改焦点，句柄失效时返回空句柄并被忽略。
        unsafe {
            let _ = SetFocus(Some(self.pane.tab));
        }
    }

    /// DPI 变化时按比例换算滚动位置（`layout` 随后会再钳制一次）。
    pub(super) fn rescale_scroll(&mut self, old_dpi: u32, new_dpi: u32) {
        self.pane.scroll_y = scale_scroll(self.pane.scroll_y, old_dpi, new_dpi);
        for slot in &mut self.pane.tab_scroll {
            *slot = scale_scroll(*slot, old_dpi, new_dpi);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_scroll_bounds_short_and_long_pages() {
        // 内容比视口短：只能停在顶部
        assert_eq!(clamp_scroll(112, 300, 500), 0);
        // 切换页后旧滚动值超过新页最大偏移：钳到最大
        assert_eq!(clamp_scroll(400, 562, 462), 100);
        // 非法负值归零
        assert_eq!(clamp_scroll(-20, 900, 400), 0);
        // 范围内保持
        assert_eq!(clamp_scroll(56, 900, 400), 56);
    }

    #[test]
    fn scale_scroll_follows_dpi_change() {
        assert_eq!(scale_scroll(100, 96, 144), 150);
        assert_eq!(scale_scroll(150, 144, 96), 100);
        assert_eq!(scale_scroll(77, 96, 96), 77);
        assert_eq!(scale_scroll(-5, 96, 144), 0);
        assert_eq!(scale_scroll(50, 0, 144), 50);
    }
}
