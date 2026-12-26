//! 设置面板布局计算：按钮栏、分组框与各控件位置和滚动范围。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::SetScrollInfo;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32::{self, ScrollInfo};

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
        let view_h = (height - bar).max(0);
        self.view_h = view_h;

        unsafe {
            let _ = SetWindowPos(
                self.scroll,
                None,
                0,
                0,
                width,
                view_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }

        let pad = self.px(10);
        let bw = self.px(110);
        let bw2 = self.px(80);
        let bh = self.px(30);
        let by = view_h + (bar - bh) / 2;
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

        let padx = self.px(14);
        let pady = self.px(10);
        let gap = self.px(10);
        let content_w = (width - padx * 2).max(self.px(220));

        let mut group_tops: Vec<i32> = Vec::new();
        let mut group_heights: Vec<i32> = Vec::new();
        let mut y = pady;
        for (_, h) in &self.group_defs {
            group_tops.push(y);
            group_heights.push(self.px(*h));
            y += self.px(*h) + gap;
        }
        self.content_h = if group_tops.is_empty() {
            0
        } else {
            y - gap + pady
        };

        for (index, hwnd) in self.groups.iter().enumerate() {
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
            }
        }

        for item in &self.placements {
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
            }
        }

        // 控件是整块搬过去的：原位置留下的像素没人擦，会把旧文字留在面板上。
        // 容器（不裁剪子窗口）先把自己整片补一遍底色，再让分组框和控件各自重画。
        unsafe {
            let _ = InvalidateRect(Some(self.scroll), None, true);
            let _ = UpdateWindow(self.scroll);
            for hwnd in self
                .groups
                .iter()
                .copied()
                .chain(self.placements.iter().map(|item| item.hwnd))
            {
                let _ = InvalidateRect(Some(hwnd), None, true);
                let _ = UpdateWindow(hwnd);
            }
            // 表头是 ListView 自己的子窗口，只画文字不擦底色：滚动后会被窗体上方残留的像素顶出来，
            // 看到颜色值、热键之类的旧文字混在「布局 / 结构 / 用于显示器」里。单独补一次重画。
            let header = HWND(w32::send(self.list, w32::LVM_GETHEADER, 0, 0) as *mut _);
            if !header.0.is_null() {
                let _ = InvalidateRect(Some(header), None, true);
                let _ = UpdateWindow(header);
            }
        }

        let info = ScrollInfo {
            cb_size: std::mem::size_of::<ScrollInfo>() as u32,
            f_mask: w32::SIF_RANGE | w32::SIF_PAGE | w32::SIF_POS,
            n_min: 0,
            n_max: self.content_h.max(0),
            n_page: view_h.max(0) as u32,
            n_pos: self.scroll_y,
            n_track_pos: 0,
        };
        unsafe {
            SetScrollInfo(
                self.scroll,
                SB_VERT,
                &info as *const ScrollInfo as *const SCROLLINFO,
                true,
            );
            // 子控件是搬过去的，不是重绘出来的；不强制整片重画就会看到滚动前的残影
            let _ = RedrawWindow(
                Some(self.scroll),
                None,
                None,
                RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_ERASE | RDW_UPDATENOW,
            );
        }
    }
}
