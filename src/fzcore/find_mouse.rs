//! 寻找鼠标指针：快速左右晃动鼠标时，在光标处显示一个放大版指针并平滑淡出（仿 macOS 手感）。
//!
//! 分工：`find_mouse_detect`（晃动判定纯逻辑）、`find_mouse_hook`（`WH_MOUSE_LL` 轻量采样与坐标跟随）、
//! `find_mouse_anim`（时间轴与缓动，纯逻辑）、`find_mouse_geom`（窗口几何与光晕，纯逻辑）、
//! `find_mouse_cursor_ids`（光标槽位表与编解码，纯逻辑）、`find_mouse_cursor`/`find_mouse_cursor_icon`
//! （系统光标隐藏/恢复与形状识别）、`find_mouse_icon`（16 种光标源图预加载）、`find_mouse_scale`
//! （CPU 双三次重采样，纯函数）、`find_mouse_canvas`/`find_mouse_paint`（预乘 alpha 画布与逐帧合成）、
//! `find_mouse_win`（分层覆盖层窗口与 `UpdateLayeredWindow`）、`find_mouse_session`（一次动画的会话）。
//! 本模块只做编排：钩子投递消息 → 建会话（隐藏系统光标）→ 约 60fps 计时器逐帧合成 → 播完收起并恢复光标。

use std::sync::Mutex;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::atomic_hwnd::AtomicHwnd;

pub(crate) use super::messages::{WM_APP_FIND_MOUSE, WM_APP_FIND_MOUSE_CURSOR};

#[path = "find_mouse_anim.rs"]
pub(super) mod anim;
#[path = "find_mouse_canvas.rs"]
mod canvas;
#[path = "find_mouse_cursor.rs"]
mod cursor;
#[path = "find_mouse_cursor_icon.rs"]
mod cursor_icon;
#[path = "find_mouse_cursor_ids.rs"]
mod cursor_ids;
#[path = "find_mouse_detect.rs"]
pub(super) mod detect;
#[path = "find_mouse_geom.rs"]
mod geom;
#[path = "find_mouse_hook.rs"]
pub(super) mod hook;
#[path = "find_mouse_icon.rs"]
mod icon;
#[path = "find_mouse_paint.rs"]
mod paint;
#[path = "find_mouse_params.rs"]
pub(super) mod params;
#[path = "find_mouse_scale.rs"]
mod scale;
#[path = "find_mouse_session.rs"]
mod session;
#[path = "find_mouse_timing.rs"]
mod timing;
#[path = "find_mouse_win.rs"]
mod win;

pub(super) use params::{params_from, Params};

use session::Session;

/// 主窗口计时器 id：逐帧推进放大动画（主窗口已用 1 探活、2 闪现、3 旋转提交，此处用 4）。
pub(super) const TIMER_FIND_MOUSE: usize = 4;
/// 帧间隔（毫秒，约 60fps）。
const FRAME_MS: u32 = 16;

static HOST: AtomicHwnd = AtomicHwnd::new();
static SESSION: Mutex<Option<Session>> = Mutex::new(None);

/// 记录本体主窗口句柄（触发消息的投递目标与计时器宿主）。
pub(super) fn set_host(hwnd: HWND) {
    HOST.set(hwnd);
}

/// 启动或配置热加载后同步：开启则装钩子，关闭则卸钩子并立刻收起动画与计时器。
pub(super) fn sync(enabled: bool) {
    if enabled {
        if let Some(hwnd) = HOST.get() {
            if hook::install(hwnd) {
                // 自愈恢复（每进程一次）：上次异常退出若把系统光标留成全透明，这里先还原
                cursor::self_heal();
                hook::health::set_check_active(true);
            }
            // 装钩子后立刻按光标所在显示器校准阈值，首次触发前不必等一次动画播完
            calibrate_threshold();
        }
        return;
    }
    hook::health::set_check_active(false);
    hook::uninstall();
    stop();
}

/// 本体周期计时器调用：检测 `WH_MOUSE_LL` 是否被系统静默摘钩并重装（仅开关开启时生效）。
pub(super) fn ensure_alive() {
    hook::health::ensure_alive();
}

/// 按当前设置同步（配置热加载后由主窗口消息循环调用）。
pub(super) fn reload() {
    let enabled = super::state::with(|s| s.settings.find_my_mouse);
    sync(enabled);
    // 参数可能已改（倍率/时长/光晕）：收起进行中的动画，下次晃动按新参数重来
    stop();
}

/// 主窗口收到晃动消息：在光标处开始放大动画；动画进行中再次晃动则从当前帧平滑重启。
pub(super) fn on_shake() {
    let Some(params) = current_params() else {
        // 关闭开关后消息队列里可能还残留一条晃动消息：读不到参数（开关已关）就跳过
        return;
    };
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    match cell.as_mut() {
        Some(session) => session.restart(),
        None => {
            *cell = Session::start(params);
            if cell.is_some() {
                start_timer();
            }
        }
    }
}

/// 从当前设置派生动画参数；寻找鼠标关闭时返回 `None`。
fn current_params() -> Option<Params> {
    super::state::with(|s| {
        let cfg = &s.settings;
        cfg.find_my_mouse.then(|| {
            params_from(
                cfg.find_my_mouse_zoom,
                cfg.find_my_mouse_duration,
                cfg.find_my_mouse_glow,
            )
        })
    })
}

/// 主窗口计时器到点：推进一帧；Esc 提前进入淡出，播完则收起窗口、停表并释放会话资源。
pub(super) fn on_timer() {
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    let Some(session) = cell.as_mut() else {
        // 会话已结束（例如中途被关闭开关）：补一次停表，不留空转计时器
        stop_timer();
        return;
    };
    if session.advance(hook::escape_down()) {
        win::hide();
        *cell = None;
        stop_timer();
        // 动画期间光标可能已移到另一台显示器（不同 DPI）：播完后重新校准阈值
        calibrate_threshold();
    }
}

/// 主窗口收到光标移动消息（动画激活时钩子合并投递）：立即按最新坐标/形状重呈现。
pub(super) fn on_cursor_moved() {
    let hint = hook::take_cursor_point();
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(session) = cell.as_mut() {
        session.follow(hint);
    }
}

/// 按光标当前所在显示器校准晃动阈值（装钩子时与每次动画结束后各一次）。
fn calibrate_threshold() {
    if let Some(dpi) = cursor::cursor_dpi() {
        hook::set_dpi(dpi);
    }
}

/// 立即结束当前动画并收起覆盖层（关闭开关或显示配置变化时调用）。
pub(super) fn stop() {
    let mut cell = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    win::hide();
    *cell = None;
    stop_timer();
}

/// 进程退出清理：卸钩子、收起动画并销毁覆盖层窗口。
pub(super) fn shutdown() {
    hook::health::set_check_active(false);
    hook::uninstall();
    stop();
    win::destroy();
}

fn start_timer() {
    let Some(host) = HOST.get() else {
        return;
    };
    // 同一个 id 重复调用只会重置间隔，不会累积多个计时器
    unsafe {
        let _ = SetTimer(Some(host), TIMER_FIND_MOUSE, FRAME_MS, None);
    }
}

fn stop_timer() {
    let Some(host) = HOST.get() else {
        return;
    };
    unsafe {
        let _ = KillTimer(Some(host), TIMER_FIND_MOUSE);
    }
}

#[cfg(test)]
#[path = "find_mouse_tests.rs"]
mod tests;
