//! 寻找鼠标指针：快速左右晃动鼠标时，在光标处显示一个放大版指针并平滑淡出（仿 macOS 手感）。
//!
//! 分工：`find_mouse_detect`（晃动判定纯逻辑）、`find_mouse_hook`（`WH_MOUSE_LL` 轻量采样）、
//! `find_mouse_anim`（时间轴与缓动，纯逻辑）、`find_mouse_geom`（窗口几何与光晕，纯逻辑）、
//! `find_mouse_icon`（系统光标取图）、`find_mouse_paint`（预乘 alpha 画布与逐帧合成）、
//! `find_mouse_win`（分层覆盖层窗口与 `UpdateLayeredWindow`）。
//! 本模块只做编排：钩子投递消息 → 建会话 → 60fps 计时器逐帧合成 → 播完收窗口。

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, KillTimer, SetTimer, WM_APP,
};

#[path = "find_mouse_anim.rs"]
mod anim;
#[path = "find_mouse_detect.rs"]
mod detect;
#[path = "find_mouse_geom.rs"]
mod geom;
#[path = "find_mouse_hook.rs"]
mod hook;
#[path = "find_mouse_icon.rs"]
mod icon;
#[path = "find_mouse_paint.rs"]
mod paint;
#[path = "find_mouse_win.rs"]
mod win;

use anim::{Frame, Timeline, RENDER_SCALE};
use geom::Geometry;

/// 主窗口消息：晃动判定成立，请求在光标处播放放大动画
/// （主窗口已占用 `WM_APP + 3..=7`，此处顺延到 +8）。
pub(super) const WM_APP_FIND_MOUSE: u32 = WM_APP + 8;
/// 主窗口计时器 id：逐帧推进放大动画（主窗口已用 1 探活、2 闪现、3 旋转提交，此处用 4）。
pub(super) const TIMER_FIND_MOUSE: usize = 4;
/// 帧间隔（毫秒，约 60fps）。
const FRAME_MS: u32 = 16;

static HOST: AtomicIsize = AtomicIsize::new(0);
static SESSION: Mutex<Option<Session>> = Mutex::new(None);

/// 一次放大动画的会话：光标副本、窗口几何与两块画布；`Drop` 时释放图标副本与 GDI 资源。
struct Session {
    icon: icon::Captured,
    geo: Geometry,
    timeline: Timeline,
    frame: Frame,
    /// 覆盖层画布（窗口大小，逐帧合成）。
    canvas: paint::Canvas,
    /// 临时画布（按最大倍率预留），单独承载 `DrawIconEx` 放大后的指针。
    scratch: paint::Canvas,
}

fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

fn as_hwnd(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}

/// 记录本体主窗口句柄（触发消息的投递目标与计时器宿主）。
pub(super) fn set_host(hwnd: HWND) {
    HOST.store(hwnd.0 as isize, Ordering::Release);
}

/// 启动或配置热加载后同步：开启则装钩子，关闭则卸钩子并立刻收起动画与计时器。
pub(super) fn sync(enabled: bool) {
    if enabled {
        let raw = HOST.load(Ordering::Acquire);
        if raw != 0 {
            hook::install(as_hwnd(raw));
        }
        return;
    }
    hook::uninstall();
    stop();
}

/// 按当前设置同步（配置热加载后由主窗口消息循环调用）。
pub(super) fn reload() {
    let enabled = super::state::with(|s| s.settings.find_my_mouse);
    sync(enabled);
}

/// 主窗口收到晃动消息：在光标处开始放大动画；动画进行中再次晃动则从当前帧平滑重启。
pub(super) fn on_shake() {
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(session) = cell.as_mut() {
        let now = now_ms();
        session.timeline.restart(now, session.frame);
        session.frame = session.timeline.tick(now);
        present(session);
        return;
    }
    *cell = start();
}

/// 主窗口计时器到点：推进一帧；Esc 提前进入淡出，播完则收起窗口、停表并释放会话资源。
pub(super) fn on_timer() {
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    let Some(session) = cell.as_mut() else {
        // 会话已结束（例如中途被关闭开关）：补一次停表，不留空转计时器
        stop_timer();
        return;
    };
    let now = now_ms();
    if hook::escape_down() {
        session.timeline.finish(now, session.frame);
    }
    let frame = session.timeline.tick(now);
    session.frame = frame;
    if frame.done {
        win::hide();
        *cell = None;
        stop_timer();
        return;
    }
    present(session);
}

/// 立即结束当前动画并收起覆盖层（关闭开关、显示配置变化与进程退出时调用）。
pub(super) fn stop() {
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    win::hide();
    *cell = None;
    stop_timer();
}

/// 进程退出清理：卸钩子、收起动画并销毁覆盖层窗口。
pub(super) fn shutdown() {
    hook::uninstall();
    stop();
    win::destroy();
}

/// 开始一次新的动画：抓取光标、按光标所在显示器 DPI 布局窗口与画布。
fn start() -> Option<Session> {
    let cursor = cursor_pos()?;
    // 光标所在显示器的 DPI 同时决定覆盖层留白与晃动位移阈值（不同缩放率手感一致）
    let dpi = super::monitor::of_point(cursor).map(|m| m.dpi).unwrap_or(96).max(96);
    hook::set_dpi(dpi);
    let icon = icon::capture()?;
    let geo = geom::geometry(
        (cursor.x, cursor.y),
        (icon.width, icon.height),
        (icon.hot_x, icon.hot_y),
        RENDER_SCALE,
        dpi,
    );
    let hwnd = win::ensure_window()?;
    let canvas = paint::Canvas::new(geo.width, geo.height)?;
    // 临时画布按最大绘制倍率预留（含回弹），并留 2px 取整余量
    let scratch_w = (icon.width as f32 * RENDER_SCALE).ceil() as i32 + 2;
    let scratch_h = (icon.height as f32 * RENDER_SCALE).ceil() as i32 + 2;
    let scratch = paint::Canvas::new(scratch_w, scratch_h)?;
    let now = now_ms();
    let mut timeline = Timeline::new(now);
    let frame = timeline.tick(now);
    let mut session = Session {
        icon,
        geo,
        timeline,
        frame,
        canvas,
        scratch,
    };
    present_hwnd(hwnd, &mut session);
    start_timer();
    Some(session)
}

/// 读取光标屏幕坐标（虚拟屏坐标，副显示器上可能为负）。
fn cursor_pos() -> Option<POINT> {
    let mut pt = POINT::default();
    unsafe { GetCursorPos(&mut pt).is_ok().then_some(pt) }
}

/// 合成一帧并呈现到覆盖层窗口。
fn present_hwnd(hwnd: HWND, session: &mut Session) {
    paint::compose(
        &mut session.canvas,
        &mut session.scratch,
        &session.icon,
        &session.geo,
        session.frame,
    );
    win::present(hwnd, &session.geo, &session.canvas);
}

/// 合成一帧并呈现（复用已存在的覆盖层窗口）。
fn present(session: &mut Session) {
    if let Some(hwnd) = win::window() {
        present_hwnd(hwnd, session);
    }
}

fn start_timer() {
    let raw = HOST.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    // 同一个 id 重复调用只会重置间隔，不会累积多个计时器
    unsafe {
        let _ = SetTimer(Some(as_hwnd(raw)), TIMER_FIND_MOUSE, FRAME_MS, None);
    }
}

fn stop_timer() {
    let raw = HOST.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    unsafe {
        let _ = KillTimer(Some(as_hwnd(raw)), TIMER_FIND_MOUSE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_and_timer_ids_do_not_collide() {
        // 与主窗口既有消息号/计时器 id 互不相同，避免动画消息被别的分支吃掉
        assert_ne!(WM_APP_FIND_MOUSE, super::super::keyboard::WM_APP_KB_KEY);
        assert_ne!(WM_APP_FIND_MOUSE, super::super::drag::WM_APP_DRAG_MOUSE);
        assert_ne!(WM_APP_FIND_MOUSE, super::super::new_window::WM_APP_NEW_WINDOW);
        assert_ne!(TIMER_FIND_MOUSE, super::super::flash::TIMER_FLASH);
        assert_ne!(TIMER_FIND_MOUSE, 1usize);
    }
}
