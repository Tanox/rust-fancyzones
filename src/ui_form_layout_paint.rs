//! 设置面板布局收尾：重绘当前页控件并同步滚动条信息。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::SetScrollInfo;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32::{self, ScrollInfo};

use super::Form;

impl Form {
    pub(super) fn sync_scroll(&mut self, visible: &[bool]) {
        // 控件是整块搬过去的：原位置留下的像素没人擦，会把旧文字留在面板上。
        // 容器（不裁剪子窗口）先把自己整片补一遍底色，再让分组框和控件各自重画。
        // SAFETY: 所有句柄都是本 `Form` 持有的子窗口；`InvalidateRect(None)` 表示整片失效，
        // 只标脏重画，不改控件状态。
        unsafe {
            let _ = InvalidateRect(Some(self.pane.scroll), None, true);
            let _ = UpdateWindow(self.pane.scroll);
            for (index, hwnd) in self.rows.groups.iter().enumerate() {
                if !visible[index] {
                    continue;
                }
                let _ = InvalidateRect(Some(*hwnd), None, true);
                let _ = UpdateWindow(*hwnd);
            }
            for item in &self.rows.placements {
                if !visible[item.group] {
                    continue;
                }
                let _ = InvalidateRect(Some(item.hwnd), None, true);
                let _ = UpdateWindow(item.hwnd);
            }
            // 表头是 ListView 自己的子窗口，只画文字不擦底色：滚动后会被窗体上方残留的像素顶出来，
            // 看到颜色值、热键之类的旧文字混在「布局 / 结构 / 用于显示器」里。单独补一次重画。
            let header = HWND(w32::send(self.inputs.list, w32::LVM_GETHEADER, 0, 0) as *mut _);
            if !header.0.is_null() {
                let _ = InvalidateRect(Some(header), None, true);
                let _ = UpdateWindow(header);
            }
        }

        let info = ScrollInfo {
            cb_size: std::mem::size_of::<ScrollInfo>() as u32,
            f_mask: w32::SIF_RANGE | w32::SIF_PAGE | w32::SIF_POS,
            n_min: 0,
            n_max: self.pane.content_h.max(0),
            n_page: self.pane.view_h.max(0) as u32,
            n_pos: self.pane.scroll_y,
            n_track_pos: 0,
        };
        // SAFETY: `info` 是本栈帧的滚动信息副本，`&info as *const _` 在调用期间有效；
        // `SCROLLINFO::cbSize` 已按结构体大小填好。
        unsafe {
            SetScrollInfo(
                self.pane.scroll,
                SB_VERT,
                &info as *const ScrollInfo as *const SCROLLINFO,
                true,
            );
            // 子控件是搬过去的，不是重绘出来的；不强制整片重画就会看到滚动前的残影
            let _ = RedrawWindow(
                Some(self.pane.scroll),
                None,
                None,
                RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_ERASE | RDW_UPDATENOW,
            );
        }
    }
}
