//! 放大动画会话：光标副本 + 窗口几何 + 两块画布，负责开始、重触发与逐帧呈现。
//! 会话由 `find_mouse` 放进静态 `SESSION`；`Drop` 时释放图标副本（`DestroyIcon`）与 GDI 画布。

use windows::Win32::Foundation::POINT;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::anim::{render_scale, Frame, Timeline};
use super::canvas::Canvas;
use super::geom::{self, Geometry};
use super::hook;
use super::icon::{self, Captured};
use super::paint;
use super::win;
use super::Params;

/// 一次放大动画的全部状态。
pub(super) struct Session {
    icon: Captured,
    geo: Geometry,
    timeline: Timeline,
    frame: Frame,
    /// 覆盖层画布（窗口大小，逐帧合成）。
    canvas: Canvas,
    /// 临时画布（按最大绘制倍率预留），单独承载 `DrawIconEx` 放大后的指针。
    scratch: Canvas,
    /// 本次动画是否铺光晕（跟随设置）。
    glow: bool,
}

impl Session {
    /// 开始一次新的动画：抓取光标、按光标所在显示器 DPI 布局窗口与画布。
    pub(super) fn start(params: Params) -> Option<Session> {
        let cursor = cursor_pos()?;
        // 光标所在显示器的 DPI 同时决定覆盖层留白与晃动位移阈值（不同缩放率手感一致）
        let dpi = dpi_at(cursor);
        hook::set_dpi(dpi);
        let render = render_scale(params.max_scale);
        let icon = icon::capture()?;
        let geo = geom::geometry(
            (cursor.x, cursor.y),
            (icon.width, icon.height),
            (icon.hot_x, icon.hot_y),
            render,
            dpi,
        );
        win::ensure_window()?;
        let canvas = Canvas::new(geo.width, geo.height)?;
        // 临时画布按最大绘制倍率预留（含回弹），并留 2px 取整余量
        let scratch_w = (icon.width as f32 * render).ceil() as i32 + 2;
        let scratch_h = (icon.height as f32 * render).ceil() as i32 + 2;
        let scratch = Canvas::new(scratch_w, scratch_h)?;
        let now = now_ms();
        let mut timeline = Timeline::configured(now, params.max_scale, params.timing);
        let frame = timeline.tick(now);
        let mut session = Session {
            icon,
            geo,
            timeline,
            frame,
            canvas,
            scratch,
            glow: params.glow,
        };
        session.present();
        Some(session)
    }

    /// 再次晃动：以当前帧为起点重新放大并立即呈现，避免画面跳变。
    pub(super) fn restart(&mut self) {
        let now = now_ms();
        self.timeline.restart(now, self.frame);
        self.frame = self.timeline.tick(now);
        self.present();
    }

    /// 推进一帧并呈现；返回 `true` 表示动画已播完（调用方收起窗口并停表）。
    pub(super) fn advance(&mut self, escape: bool) -> bool {
        let now = now_ms();
        if escape {
            self.timeline.finish(now, self.frame);
        }
        self.frame = self.timeline.tick(now);
        if self.frame.done {
            return true;
        }
        self.present();
        false
    }

    /// 合成当前帧并呈现到覆盖层窗口（窗口已存在）。
    pub(super) fn present(&mut self) {
        let Some(hwnd) = win::window() else {
            return;
        };
        paint::compose(
            &mut self.canvas,
            &mut self.scratch,
            &self.icon,
            &self.geo,
            self.frame,
            self.glow,
        );
        win::present(hwnd, &self.geo, &self.canvas);
    }
}

fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

/// 读取光标屏幕坐标（虚拟屏坐标，副显示器上可能为负）。
fn cursor_pos() -> Option<POINT> {
    let mut pt = POINT::default();
    unsafe { GetCursorPos(&mut pt).is_ok().then_some(pt) }
}

/// 光标当前所在显示器的 DPI（下限 96）：用于在动画开始前校准晃动位移阈值。
pub(super) fn cursor_dpi() -> Option<u32> {
    cursor_pos().map(dpi_at)
}

/// 按光标位置取显示器 DPI（取不到或低于 96 时回落 96，避免阈值恒为 0）。
fn dpi_at(pt: POINT) -> u32 {
    super::super::monitor::of_point(pt)
        .map(|m| m.dpi)
        .unwrap_or(96)
        .max(96)
}
