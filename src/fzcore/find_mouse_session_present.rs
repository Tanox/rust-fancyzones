//! 会话的呈现管线：按最新位置/DPI/形状同步 → 需要时重建几何与画布 → 合成当前帧 → 交给覆盖层窗口。
//! 画布内容未变（帧参数与形状槽位都没变）时只移动覆盖层窗口，不重绘。

use windows::Win32::Foundation::POINT;

use super::super::canvas::Canvas;
use super::super::cursor;
use super::super::cursor_ids::resolve_slot;
use super::super::geom;
use super::super::paint;
use super::super::win;
use super::Session;

impl Session {
    /// 呈现当前帧：按最新位置/形状/DPI 同步；画布内容未变时只移动覆盖层窗口。
    pub(super) fn present_at(&mut self, hint: Option<(i32, i32)>) {
        let Some(hwnd) = win::window() else {
            return;
        };
        let Some((x, y)) = hint.or_else(|| cursor::cursor_pos().map(|p| (p.x, p.y))) else {
            return;
        };
        if !self.sync_cursor(x, y) {
            return;
        }
        let key = (self.frame, self.slot);
        if self.composed != Some(key) {
            self.compose();
            self.composed = Some(key);
        }
        win::present(hwnd, &self.geo, &self.canvas);
    }

    /// 跟随光标：更新窗口位置（仅平移）、跨显示器 DPI 与形状切换（重建几何/画布）。
    /// 返回 `false` 表示重建失败（本帧不呈现，下一帧重试）。
    fn sync_cursor(&mut self, x: i32, y: i32) -> bool {
        let dpi = cursor::dpi_at(POINT { x, y });
        if dpi != self.dpi {
            if !self.rebuild(x, y, dpi) {
                return false;
            }
        } else {
            // 同一显示器内移动：画布内容不变，只把覆盖层窗口挪到新位置
            self.geo.x = x - self.geo.anchor_x;
            self.geo.y = y - self.geo.anchor_y;
        }
        let detected = cursor::active_slot(&self.sources);
        let slot = resolve_slot(self.slot, detected, self.sources.count());
        if slot != self.slot {
            let previous = std::mem::replace(&mut self.slot, slot);
            if !self.rebuild(x, y, self.dpi) {
                self.slot = previous;
                return false;
            }
        }
        true
    }

    /// 按当前槽位与 DPI 重建窗口几何：尺寸变化时才重建画布，并标记画布需重新合成。
    fn rebuild(&mut self, x: i32, y: i32, dpi: u32) -> bool {
        let Some(image) = self.sources.image(self.slot) else {
            return false;
        };
        let geo = geom::geometry(
            (x, y),
            (image.width, image.height),
            (image.hot_x, image.hot_y),
            self.render,
            dpi,
        );
        if geo.width != self.canvas.width() || geo.height != self.canvas.height() {
            let Some(canvas) = Canvas::new(geo.width, geo.height) else {
                return false;
            };
            self.canvas = canvas;
        }
        self.geo = geo;
        self.dpi = dpi;
        self.composed = None;
        true
    }

    /// 合成当前帧到画布（光晕 + 重采样指针 + 整体不透明度）。
    fn compose(&mut self) {
        let Some(image) = self.sources.image(self.slot) else {
            return;
        };
        paint::compose(
            &mut self.canvas,
            image,
            &self.geo,
            self.frame,
            self.glow,
            &mut self.row,
        );
    }
}
