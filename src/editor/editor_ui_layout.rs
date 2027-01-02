//! 编辑器版面：子控件落位、DPI 变更响应与初始窗口矩形（含工作区钳制）。
//! 控件创建见 `editor_ui_controls.rs`，窗口过程见 `editor_ui.rs`。

use std::ffi::c_void;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::draw_util;
use crate::platform as p;

use super::cards_api;
use super::ui::Editor;

fn place(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) {
    // SAFETY: 只做定位，句柄全部由调用方持有；`SetWindowPos` 失败被忽略。
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            x,
            y,
            w.max(1),
            h.max(1),
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

impl Editor {
    /// 按当前客户区与 `scale` 重排全部子控件（卡片区固定 416 逻辑像素宽）。
    pub(super) fn layout(&mut self) {
        let mut client = RECT::default();
        // SAFETY: `client` 是本帧栈变量出参，`self.hwnd` 在 `WM_SIZE` 处理期间有效。
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut client);
        }
        let s = self.scale;
        let px = |v: f32| (v * s).round() as i32;
        let margin = px(12.0);
        let header_y = px(10.0);
        let label_h = px(18.0);
        let top = px(36.0);
        let bottom = (client.bottom - px(132.0)).max(top + px(80.0));
        let cards_w = px(416.0);
        place(self.cards, margin, top, cards_w, bottom - top);
        let preview_left = margin + cards_w + margin;
        let preview_right = (client.right - margin).max(preview_left + px(80.0));
        self.preview_rect = RECT {
            left: preview_left,
            top,
            right: preview_right,
            bottom,
        };
        place(
            self.preview_label,
            preview_left,
            header_y,
            preview_right - preview_left,
            label_h,
        );

        let y1 = bottom + px(10.0);
        let edit_h = px(24.0);
        let edit_y = y1 + px(20.0);
        let name_w = px(340.0);
        let spacing_x = margin + name_w + px(16.0);
        place(self.name_label, margin, y1, name_w, label_h);
        place(self.name_edit, margin, edit_y, name_w, edit_h);
        place(self.spacing_label, spacing_x, y1, px(98.0), label_h);
        place(self.spacing_edit, spacing_x, edit_y, px(90.0), edit_h);
        self.layout_hotkey(spacing_x + px(102.0), y1, edit_y, edit_h);

        let y2 = edit_y + edit_h + px(10.0);
        let gap = px(8.0);
        let btn_w = px(80.0);
        let btn_h = px(28.0);
        let right = client.right - margin;
        let buttons_w = btn_w * 5 + gap * 4;
        let info_w = (right - buttons_w - margin - gap).max(px(160.0));
        place(self.monitor_label, margin, y2, info_w, label_h);
        // 状态/帮助文字独占一行、通栏宽度：旧版挤在按钮左侧 476px 里被窗口右缘截断
        place(
            self.status,
            margin,
            y2 + btn_h + px(6.0),
            right - margin,
            label_h,
        );
        let mut x = right - btn_w;
        for hwnd in [
            self.btn_close,
            self.btn_save,
            self.btn_delete,
            self.btn_new,
            self.btn_defaults,
        ] {
            place(hwnd, x, y2, btn_w, btn_h);
            x -= btn_w + gap;
        }
    }

    /// `WM_DPICHANGED`：先换字体、再重排、最后按系统建议矩形落位（顺序不可调换）。
    pub(super) fn on_dpi_changed(&mut self, wparam: WPARAM, lparam: LPARAM) {
        let dpi = (wparam.0 & 0xFFFF) as u32;
        if dpi == 0 {
            return;
        }
        let old_font = self.font;
        let old_bold = self.font_bold;
        self.scale = draw_util::dpi_scale(dpi);
        self.font = p::font(draw_util::FONT_FACE, 9.0, dpi, false);
        self.font_bold = p::font(draw_util::FONT_FACE, 9.0, dpi, true);
        for hwnd in [
            self.preview_label,
            self.name_label,
            self.spacing_label,
            self.monitor_label,
            self.status,
            self.name_edit,
            self.spacing_edit,
            self.hotkey_label,
            self.hotkey_edit,
            self.btn_save,
            self.btn_close,
            self.btn_new,
            self.btn_delete,
            self.btn_defaults,
        ] {
            p::set_font(hwnd, self.font);
        }
        cards_api::set_font(self.cards, self.font, self.font_bold);
        cards_api::set_scale(self.cards, self.scale);
        self.layout();
        // SAFETY: 旧字体只在换过字体后才非空，且已不挂在控件上，各释放一次。
        unsafe {
            if !old_font.0.is_null() {
                let _ = DeleteObject(old_font.into());
            }
            if !old_bold.0.is_null() {
                let _ = DeleteObject(old_bold.into());
            }
        }
        // SAFETY: `lparam` 由系统在本次消息里传入并指向活到回调返回的 `RECT`，这里只做一次拷贝解引用。
        let suggested = unsafe { *(lparam.0 as *const RECT) };
        if suggested.right > suggested.left && suggested.bottom > suggested.top {
            // SAFETY: `self.hwnd` 有效；`suggested` 是上面拷贝出来的值，不是指针。
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        self.redraw_all();
    }
}

/// 初始窗口矩形：940×640 逻辑像素按 DPI 缩放，钳到工作区并居中；SPI 失败退回屏幕尺寸。
pub(super) fn initial_rect(dpi: u32) -> (i32, i32, i32, i32) {
    let scale = draw_util::dpi_scale(dpi);
    let mut work = RECT::default();
    // SAFETY: 出参 `work` 是本帧 `RECT`，`SystemParametersInfoW` 只在本调用内写它。
    let queried = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut RECT as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
    };
    if !queried {
        work = RECT {
            left: 0,
            top: 0,
            // SAFETY: 无入参的纯查询，失败返回 0 由下面按最小尺寸兜底。
            right: unsafe { GetSystemMetrics(SM_CXSCREEN) },
            // SAFETY: 同上，纵向系统度量。
            bottom: unsafe { GetSystemMetrics(SM_CYSCREEN) },
        };
    }
    let work_w = (work.right - work.left).max(1);
    let work_h = (work.bottom - work.top).max(1);
    let min_h = (460.0 * scale).round() as i32;
    let w = draw_util::scaled(dpi, 940).min(work_w).max(1);
    let h = draw_util::scaled(dpi, 640)
        .min(work_h - (16.0 * scale).round() as i32)
        .max(min_h)
        .min(work_h);
    let x = work.left + (work_w - w) / 2;
    let y = work.top + (work_h - h) / 2;
    (x, y, w, h)
}
