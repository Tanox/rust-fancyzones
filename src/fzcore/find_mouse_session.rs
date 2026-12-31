//! 放大动画会话：预加载的光标源图 + 窗口几何 + 画布，负责开始、重触发、逐帧跟随与呈现。
//! 会话由 `find_mouse` 放进静态 `SESSION`；`Drop` 时关闭钩子跟踪、恢复系统光标并释放 GDI 画布。

use windows::Win32::Foundation::POINT;
use windows::Win32::System::SystemInformation::GetTickCount64;

use super::anim::{render_scale, Frame, Timeline};
use super::canvas::Canvas;
use super::cursor::{self, Hidden};
use super::cursor_ids::{resolve_slot, ARROW_SLOT};
use super::geom::{self, Geometry};
use super::hook;
use super::icon::{self, Sources};
use super::paint;
use super::win;
use super::Params;

/// 一次放大动画的全部状态。
pub(super) struct Session {
    sources: Sources,
    /// 当前源图形状槽位（随系统光标类型切换）。
    slot: usize,
    geo: Geometry,
    /// 光标所在显示器 DPI（变化时重建几何与画布）。
    dpi: u32,
    /// 预留倍率（窗口与画布按它布局，含回弹余量）。
    render: f32,
    timeline: Timeline,
    frame: Frame,
    canvas: Canvas,
    /// 重采样中间行缓冲（跨帧复用，避免每帧重新分配）。
    row: Vec<[f32; 4]>,
    /// 本次动画是否铺光晕（跟随设置）。
    glow: bool,
    /// 隐藏系统光标的 RAII 守卫（`Drop` 时恢复系统光标）。
    hidden: Hidden,
    /// 上次合成画布时的（帧参数, 形状槽位）：不变时只移动窗口、不重绘。
    composed: Option<(Frame, usize)>,
}

impl Session {
    /// 开始一次新的动画：预加载源图、抓取当前形状、按光标所在显示器 DPI 布局窗口与画布。
    pub(super) fn start(params: Params) -> Option<Session> {
        let pos = cursor::cursor_pos()?;
        let dpi = cursor::dpi_at(pos);
        hook::set_dpi(dpi);
        let render = render_scale(params.max_scale);
        // 必须在隐藏系统光标之前预加载 16 种原始光标（隐藏后 LoadCursorW 只能拿到全透明替身）
        let sources = icon::preload()?;
        let slot = resolve_slot(ARROW_SLOT, cursor::active_slot(&sources), sources.count());
        let image = sources.image(slot)?;
        let geo = geom::geometry(
            (pos.x, pos.y),
            (image.width, image.height),
            (image.hot_x, image.hot_y),
            render,
            dpi,
        );
        win::ensure_window()?;
        let canvas = Canvas::new(geo.width, geo.height)?;
        let now = now_ms();
        let mut timeline = Timeline::configured(now, params.max_scale, params.timing);
        let frame = timeline.tick(now);
        let mut session = Session {
            sources,
            slot,
            geo,
            dpi,
            render,
            timeline,
            frame,
            canvas,
            row: Vec::new(),
            glow: params.glow,
            hidden: Hidden::inactive(),
            composed: None,
        };
        // 顺序：先呈现第一帧（画布已含放大指针），再隐藏系统光标，避免出现无指针的一瞬
        session.present_at(Some((pos.x, pos.y)));
        session.hidden = Hidden::install();
        hook::set_tracking(true);
        Some(session)
    }

    /// 再次晃动：以当前帧为起点重新放大并立即呈现，避免画面跳变（系统光标保持隐藏）。
    pub(super) fn restart(&mut self) {
        let now = now_ms();
        self.timeline.restart(now, self.frame);
        self.frame = self.timeline.tick(now);
        self.present_at(None);
    }

    /// 推进一帧并呈现；返回 `true` 表示动画已播完（调用方先收起窗口再释放会话）。
    pub(super) fn advance(&mut self, escape: bool) -> bool {
        let now = now_ms();
        if escape {
            self.timeline.finish(now, self.frame);
        }
        self.frame = self.timeline.tick(now);
        if self.frame.done {
            return true;
        }
        self.present_at(None);
        false
    }

    /// 钩子投递光标移动后的即时跟随：按最新坐标重呈现当前帧（不推进时间轴）。
    pub(super) fn follow(&mut self, hint: Option<(i32, i32)>) {
        self.present_at(hint);
    }

    /// 呈现当前帧：按最新位置/形状/DPI 同步；画布内容未变时只移动覆盖层窗口。
    fn present_at(&mut self, hint: Option<(i32, i32)>) {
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

impl Drop for Session {
    fn drop(&mut self) {
        // 先停钩子跟踪，再由字段 `hidden` 的 `Drop` 还原系统光标（调用方已先收起覆盖层）
        hook::set_tracking(false);
    }
}

fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}
