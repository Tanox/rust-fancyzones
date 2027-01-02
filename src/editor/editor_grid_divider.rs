//! 网格边线拖动交互：命中行/列边线后拖动调整相邻两段比例，实时更新预览，松手写回自定义布局。

use std::sync::Mutex;

use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};

use crate::i18n;

use super::super::grid::{self, Divider};
use super::super::ui::Editor;

/// 边线命中阈值（预览区像素）。
const LINE_PX: f32 = 6.0;

#[derive(Clone, Copy)]
struct DividerDrag {
    divider: Divider,
    moved: bool,
}

static DRAG: Mutex<Option<DividerDrag>> = Mutex::new(None);

fn drag() -> std::sync::MutexGuard<'static, Option<DividerDrag>> {
    DRAG.lock().unwrap_or_else(|e| e.into_inner())
}

impl Editor {
    /// 光标在工作区内的归一化坐标与工作区像素尺寸。
    fn grid_cursor(&self, x: i32, y: i32) -> Option<((f32, f32), (f32, f32))> {
        let work = super::super::preview::work_rect_in(
            self.preview_rect,
            self.target.work_w,
            self.target.work_h,
        );
        let w = (work.right - work.left) as f32;
        let h = (work.bottom - work.top) as f32;
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        Some((
            ((x - work.left) as f32 / w, (y - work.top) as f32 / h),
            (w, h),
        ))
    }

    /// 按下时命中网格边线：开始边线拖动（返回 true 表示已接管本次按下）。
    pub(super) fn divider_down(&mut self, x: i32, y: i32) -> bool {
        let Some(((nx, ny), (w, h))) = self.grid_cursor(x, y) else {
            return false;
        };
        let Some((_, gi)) = self.current_grid() else {
            return false;
        };
        let Some(divider) = grid::divider_at(&gi, nx, ny, LINE_PX / w, LINE_PX / h) else {
            return false;
        };
        *drag() = Some(DividerDrag {
            divider,
            moved: false,
        });
        // SAFETY: `self.hwnd` 是正在处理鼠标消息的活窗口；捕获在 `ReleaseCapture`
        // 或窗口失焦时由系统自动释放，本调用不接管所有权。
        let _ = unsafe { SetCapture(self.hwnd) };
        self.redraw_preview();
        true
    }

    /// 拖动中：更新内存中的行列百分比并重绘预览（返回 true 表示正在边线拖动）。
    pub(super) fn divider_move(&mut self, x: i32, y: i32) -> bool {
        let mut guard = drag();
        let Some(state) = guard.as_mut() else {
            return false;
        };
        let Some(((nx, ny), _)) = self.grid_cursor(x, y) else {
            return true;
        };
        let Some((index, gi)) = self.current_grid() else {
            return true;
        };
        let pos = if state.divider.horizontal { ny } else { nx };
        let Some((row, col)) = grid::resize_percents(&gi, state.divider, pos) else {
            return true;
        };
        let Some(grid_info) = self.layouts.get_mut(index).and_then(|l| l.grid.as_mut()) else {
            return true;
        };
        grid_info.row_percent = row;
        grid_info.col_percent = col;
        state.moved = true;
        drop(guard);
        self.redraw_preview();
        true
    }

    /// 松手：有改动才写回 `custom-layouts.json`（返回 true 表示本次是边线拖动）。
    pub(super) fn divider_up(&mut self) -> bool {
        let Some(state) = drag().take() else {
            return false;
        };
        // SAFETY: 无入参；只有在前面 `SetCapture` 成功的前提下才有捕获可释放，多调一次仅返回 0。
        let _ = unsafe { ReleaseCapture() };
        self.redraw_preview();
        if !state.moved {
            return true;
        }
        let Some((index, gi)) = self.current_grid() else {
            return true;
        };
        let Some(uuid) = self.layouts.get(index).map(|l| l.uuid.clone()) else {
            return true;
        };
        match super::super::data::save_percents(&uuid, &gi.row_percent, &gi.col_percent) {
            Ok(()) => {
                self.reload_layouts(Some(index));
                self.set_status(i18n::t("editor_grid_resized"));
            }
            Err(err) => {
                // 写盘失败：重新读取布局，丢弃内存中的未保存改动
                self.reload_layouts(Some(index));
                self.set_status(&i18n::tf("editor_save_failed", &[&err]));
            }
        }
        true
    }
}
