//! 编辑器画布布局交互：预览区拖动分区移动、八向手柄缩放（带磁吸对齐）、双击分区删除、双击空白处新增。
//! 拖拽状态与坐标换算见 `editor_canvas_drag.rs`，模型纯逻辑见 `editor_canvas.rs`。

use windows::Win32::Foundation::{LPARAM, LRESULT, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
};

use crate::i18n;

use super::canvas::{self, CanvasInfo};
use super::canvas_drag::{drag, handle_radius, point, to_ref, Drag, Mode};
use super::canvas_snap;
use super::preview;
use super::ui::Editor;

impl Editor {
    /// 鼠标消息总入口：画布布局交给画布交互，其余（网格等）沿用网格交互。
    pub(super) fn on_pointer(&mut self, msg: u32, lparam: LPARAM) -> LRESULT {
        if self.canvas_selected() {
            self.on_canvas_mouse(msg, lparam);
            LRESULT(0)
        } else {
            self.on_grid_mouse(msg, lparam)
        }
    }

    fn canvas_selected(&self) -> bool {
        self.selected
            .and_then(|index| self.layouts.get(index))
            .map(|layout| layout.kind == "canvas" && layout.canvas.is_some())
            .unwrap_or(false)
    }

    fn current_canvas(&self) -> Option<(usize, CanvasInfo)> {
        let index = self.selected?;
        let layout = self.layouts.get(index)?;
        Some((index, layout.canvas.clone()?))
    }

    fn work_rect(&self) -> RECT {
        preview::work_rect_in(self.preview_rect, self.target.work_w, self.target.work_h)
    }

    fn on_canvas_mouse(&mut self, msg: u32, lparam: LPARAM) {
        let (x, y) = point(lparam);
        match msg {
            WM_LBUTTONDOWN => self.canvas_down(x, y),
            WM_MOUSEMOVE => self.canvas_move(x, y),
            WM_LBUTTONUP => self.canvas_up(),
            WM_LBUTTONDBLCLK => self.canvas_dbl_click(x, y),
            _ => {}
        }
    }

    fn canvas_down(&mut self, x: i32, y: i32) {
        let Some((_, info)) = self.current_canvas() else {
            return;
        };
        let work = self.work_rect();
        let Some((rx, ry)) = to_ref(work, &info, x, y) else {
            return;
        };
        let radius = handle_radius(work, &info);
        let (zone, mode) = match canvas::handle_at(&info, rx, ry, radius) {
            Some((zone, anchor)) => (zone, Mode::Resize(anchor)),
            None => match canvas::zone_at(&info, rx, ry) {
                Some(zone) => (zone, Mode::Move),
                None => return,
            },
        };
        *drag() = Some(Drag {
            zone,
            mode,
            start: (rx, ry),
            origin: info.zones[zone],
        });
        // SAFETY: `self.hwnd` 是正在处理鼠标消息的编辑器窗口；捕获由系统在 `ReleaseCapture` 或失焦时释放。
        let _ = unsafe { SetCapture(self.hwnd) };
        self.redraw_preview();
    }

    fn canvas_move(&mut self, x: i32, y: i32) {
        let Some(state) = *drag() else {
            return;
        };
        let Some((index, info)) = self.current_canvas() else {
            return;
        };
        let work = self.work_rect();
        let Some((rx, ry)) = to_ref(work, &info, x, y) else {
            return;
        };
        let (dx, dy) = (rx - state.start.0, ry - state.start.1);
        let thr = canvas_snap::threshold(work.right - work.left, work.bottom - work.top, &info);
        let updated = match state.mode {
            Mode::Move => {
                let (sdx, sdy) =
                    canvas_snap::snap_move(state.origin, dx, dy, &info, state.zone, thr);
                canvas::moved(state.origin, sdx, sdy, info.ref_w, info.ref_h)
            }
            Mode::Resize(anchor) => {
                let (sdx, sdy) =
                    canvas_snap::snap_resize(state.origin, anchor, dx, dy, &info, state.zone, thr);
                canvas::resize_zone(state.origin, anchor, sdx, sdy, info.ref_w, info.ref_h)
            }
        };
        let Some(canvas) = self
            .layouts
            .get_mut(index)
            .and_then(|layout| layout.canvas.as_mut())
        else {
            return;
        };
        if canvas.zones.get(state.zone).copied() != Some(updated) {
            canvas.zones[state.zone] = updated;
            self.redraw_preview();
        }
    }

    fn canvas_up(&mut self) {
        let Some(state) = drag().take() else {
            return;
        };
        // SAFETY: 无入参；只释放本窗口先前取得的鼠标捕获。
        let _ = unsafe { ReleaseCapture() };
        self.redraw_preview();
        let Some((index, info)) = self.current_canvas() else {
            return;
        };
        if info.zones.get(state.zone).copied() != Some(state.origin) {
            self.save_canvas(index, &info);
        }
    }

    fn canvas_dbl_click(&mut self, x: i32, y: i32) {
        let Some((index, mut info)) = self.current_canvas() else {
            return;
        };
        let work = self.work_rect();
        let Some((rx, ry)) = to_ref(work, &info, x, y) else {
            return;
        };
        match canvas::zone_at(&info, rx, ry) {
            Some(zone) => {
                if canvas::remove(&mut info, zone) {
                    self.save_canvas(index, &info);
                } else {
                    self.set_status(i18n::t("editor_canvas_keep_one"));
                }
            }
            None => {
                canvas::add_at(&mut info, rx, ry);
                self.save_canvas(index, &info);
            }
        }
    }

    fn save_canvas(&mut self, index: usize, info: &CanvasInfo) {
        let Some(uuid) = self.layouts.get(index).map(|layout| layout.uuid.clone()) else {
            return;
        };
        match super::data::save_canvas(&uuid, info) {
            Ok(()) => {
                self.reload_layouts(Some(index));
                self.set_status(i18n::t("editor_canvas_changed"));
                self.redraw_preview();
            }
            Err(err) => {
                // 写盘失败：重新读取布局，丢弃内存中的未保存改动
                self.reload_layouts(Some(index));
                self.set_status(&i18n::tf("editor_save_failed", &[&err]));
            }
        }
    }
}
