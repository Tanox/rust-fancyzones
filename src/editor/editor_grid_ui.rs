//! 编辑器网格单元格交互：预览区拖动选择单元格合并为一个分区、双击已合并分区拆回单元格；
//! 拖动网格边线调整行列比例见 `editor_grid_divider.rs`。
//! 鼠标拖拽状态保存在模块内（编辑器单实例），选区像素框供预览绘制高亮。

use std::sync::Mutex;

use windows::Win32::Foundation::{LPARAM, LRESULT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
};

use crate::i18n;

use super::grid::{self, CellRect, GridInfo};
use super::ui::Editor;

#[path = "editor_grid_divider.rs"]
mod divider;

#[derive(Clone, Copy)]
struct DragSel {
    anchor: (usize, usize),
    current: (usize, usize),
}

static DRAG: Mutex<Option<DragSel>> = Mutex::new(None);

fn drag() -> std::sync::MutexGuard<'static, Option<DragSel>> {
    DRAG.lock().unwrap_or_else(|e| e.into_inner())
}

/// 编辑器窗口需要转交给网格交互的鼠标消息。
pub(super) fn is_pointer_message(msg: u32) -> bool {
    matches!(
        msg,
        WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP | WM_LBUTTONDBLCLK
    )
}

fn point(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

impl Editor {
    pub(super) fn on_grid_mouse(&mut self, msg: u32, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_LBUTTONDOWN => self.grid_down(lparam),
            WM_MOUSEMOVE => self.grid_move(lparam),
            WM_LBUTTONUP => self.grid_up(),
            WM_LBUTTONDBLCLK => self.grid_dbl_click(lparam),
            _ => {}
        }
        LRESULT(0)
    }

    fn current_grid(&self) -> Option<(usize, GridInfo)> {
        let index = self.selected?;
        let layout = self.layouts.get(index)?;
        Some((index, layout.grid.clone()?))
    }

    fn cell_at_cursor(&self, x: i32, y: i32, clamp: bool) -> Option<(usize, usize)> {
        let (_, gi) = self.current_grid()?;
        let work =
            super::preview::work_rect_in(self.preview_rect, self.target.work_w, self.target.work_h);
        let w = (work.right - work.left) as f32;
        let h = (work.bottom - work.top) as f32;
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        let mut nx = (x - work.left) as f32 / w;
        let mut ny = (y - work.top) as f32 / h;
        if clamp {
            nx = nx.clamp(0.0, 1.0);
            ny = ny.clamp(0.0, 1.0);
        }
        grid::cell_at(&gi, nx, ny)
    }

    fn grid_down(&mut self, lparam: LPARAM) {
        let (x, y) = point(lparam);
        if self.divider_down(x, y) {
            return;
        }
        let Some(cell) = self.cell_at_cursor(x, y, false) else {
            return;
        };
        *drag() = Some(DragSel {
            anchor: cell,
            current: cell,
        });
        // SAFETY: `self.hwnd` 是正在处理鼠标消息的编辑器窗口；捕获由系统在 `ReleaseCapture` 或失焦时释放。
        let _ = unsafe { SetCapture(self.hwnd) };
        self.redraw_preview();
    }

    fn grid_move(&mut self, lparam: LPARAM) {
        let (x, y) = point(lparam);
        if self.divider_move(x, y) {
            return;
        }
        if drag().is_none() {
            return;
        }
        let Some(cell) = self.cell_at_cursor(x, y, true) else {
            return;
        };
        let mut guard = drag();
        let Some(state) = guard.as_mut() else {
            return;
        };
        if state.current != cell {
            state.current = cell;
            drop(guard);
            self.redraw_preview();
        }
    }

    fn grid_up(&mut self) {
        if self.divider_up() {
            return;
        }
        let Some(state) = drag().take() else {
            return;
        };
        // SAFETY: 无入参；只释放本窗口先前取得的鼠标捕获。
        let _ = unsafe { ReleaseCapture() };
        self.redraw_preview();
        let sel = CellRect::between(state.anchor, state.current);
        if sel.is_single_cell() {
            return;
        }
        let Some((index, gi)) = self.current_grid() else {
            return;
        };
        if let Some(map) = grid::merge(&gi, sel) {
            self.save_cell_map(index, &map, "editor_grid_merged");
        }
    }

    fn grid_dbl_click(&mut self, lparam: LPARAM) {
        let (x, y) = point(lparam);
        let Some((r, c)) = self.cell_at_cursor(x, y, false) else {
            return;
        };
        let Some((index, gi)) = self.current_grid() else {
            return;
        };
        if let Some(map) = grid::split(&gi, r, c) {
            self.save_cell_map(index, &map, "editor_grid_split");
        }
    }

    fn save_cell_map(&mut self, index: usize, map: &[Vec<i32>], status_key: &'static str) {
        let Some(uuid) = self.layouts.get(index).map(|l| l.uuid.clone()) else {
            return;
        };
        match super::data::save_cell_map(&uuid, map) {
            Ok(()) => {
                self.reload_layouts(Some(index));
                self.set_status(i18n::t(status_key));
                self.redraw_preview();
            }
            Err(err) => self.set_status(&i18n::tf("editor_save_failed", &[&err])),
        }
    }

    /// 当前拖拽选区的预览像素框（供预览自绘高亮）；无拖拽或非网格返回 None。
    pub(super) fn selection_rect(&self) -> Option<RECT> {
        let state = drag().as_ref().copied()?;
        let (_, gi) = self.current_grid()?;
        let work =
            super::preview::work_rect_in(self.preview_rect, self.target.work_w, self.target.work_h);
        Some(grid::selection_rect(
            &gi,
            CellRect::between(state.anchor, state.current),
            work,
        ))
    }
}
