//! 设置面板布局计算：标签栏、按钮栏、分组框与各控件位置和滚动范围。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::tabs::{clamp_scroll, page_groups, TAB_BAR_H};
use super::Form;

impl Form {
    pub(super) fn layout(&mut self) {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rect);
        };
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let bar = self.px(52);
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

    /// 只排当前标签页的分组并定位控件，滚动高度与范围按当前页重算。
    fn layout_groups(&mut self, width: i32, view_h: i32) {
        let padx = self.px(14);
        let pady = self.px(10);
        let gap = self.px(10);
        let content_w = (width - padx * 2).max(self.px(220));

        // 只排当前标签页的分组：其余分组的框与控件隐藏，滚动高度只按当前页算。
        let active = page_groups(self.tab_index);
        let mut visible = vec![false; self.group_defs.len()];
        for &group in active {
            visible[group] = true;
        }

        let mut group_tops = vec![0i32; self.group_defs.len()];
        let mut group_heights = vec![0i32; self.group_defs.len()];
        let mut y = pady;
        for &group in active {
            let (_, height) = self.group_defs[group];
            group_heights[group] = self.px(height);
            group_tops[group] = y;
            y += group_heights[group] + gap;
        }
        self.content_h = if active.is_empty() { 0 } else { y - gap + pady };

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
                    padx,
                    top,
                    content_w,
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
            let x = padx + self.px(item.x);
            let w = if item.stretch {
                content_w - self.px(item.x) * 2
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
