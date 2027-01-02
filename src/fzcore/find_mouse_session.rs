//! 放大动画会话：预加载的光标源图 + 窗口几何 + 画布，负责开始、重触发、逐帧跟随与呈现。
//! 会话由 `find_mouse` 放进静态 `SESSION`；`Drop` 时关闭钩子跟踪、恢复系统光标并释放 GDI 画布。
//! 呈现管线（位置/DPI/形状同步 → 重建几何与画布 → 合成）在 `find_mouse_session_present`。

use windows::Win32::System::SystemInformation::GetTickCount64;

use super::anim::{render_scale, Frame, Timeline};
use super::canvas::Canvas;
use super::cursor::{self, Hidden};
use super::cursor_ids::{resolve_slot, ARROW_SLOT};
use super::geom::{self, Geometry};
use super::hook;
use super::icon::{self, Sources};
use super::win;
use super::Params;

#[path = "find_mouse_session_present.rs"]
mod present;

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

    /// 再次晃动：把缩回时间往后推并立即呈现；正在缩回时从当前倍率重新放大（不改透明度）。
    pub(super) fn shake(&mut self) {
        let now = now_ms();
        self.timeline.touch(now, self.frame);
        self.frame = self.timeline.tick(now);
        self.present_at(None);
    }

    /// 推进一帧并呈现；返回 `true` 表示动画已播完（调用方先收起窗口再释放会话）。
    /// 帧参数没变时（保持阶段）不重绘画布，只由跟随消息负责平移窗口。
    pub(super) fn advance(&mut self, escape: bool) -> bool {
        let now = now_ms();
        if escape {
            self.timeline.finish(now, self.frame);
        }
        let next = self.timeline.tick(now);
        if next.done {
            self.frame = next;
            return true;
        }
        if next != self.frame {
            self.frame = next;
            self.present_at(None);
        }
        false
    }

    /// 钩子投递光标移动后的即时跟随：续期静止判定并按最新坐标重呈现当前帧。
    pub(super) fn follow(&mut self, hint: Option<(i32, i32)>) {
        let now = now_ms();
        self.timeline.touch(now, self.frame);
        let next = self.timeline.tick(now);
        if next != self.frame {
            self.frame = next;
        }
        self.present_at(hint);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // 先停钩子跟踪，再由字段 `hidden` 的 `Drop` 还原系统光标（调用方已先收起覆盖层）
        hook::set_tracking(false);
    }
}

fn now_ms() -> u64 {
    // SAFETY: 无入参的系统计时器读数，不涉及任何指针。
    unsafe { GetTickCount64() }
}
