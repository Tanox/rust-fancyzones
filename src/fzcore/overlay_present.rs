//! 覆盖层呈现：只在真需要时改分层属性与窗口位置，并同步补画一帧。
//! 重复 `SetLayeredWindowAttributes` / `SetWindowPos(SWP_SHOWWINDOW)` 会让整窗重新合成，
//! 配合异步 `WM_PAINT` 就会出现「蓝色区域一帧消失一帧出现」的闪烁。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{RedrawWindow, RDW_INVALIDATE, RDW_NOERASE, RDW_UPDATENOW};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::overlay_render::KEY_COLOR;
use crate::fzcore::settings::Settings;

/// 已经应用到某个覆盖层窗口的分层透明度与几何。
#[derive(Clone, Copy, PartialEq)]
struct Applied {
    alpha: u8,
    rect: RECT,
}

static APPLIED: OnceLock<Mutex<HashMap<isize, Applied>>> = OnceLock::new();

fn applied() -> &'static Mutex<HashMap<isize, Applied>> {
    APPLIED.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 整体透明度：设置值 0–100 映射到 30–200（与历史行为一致）。
fn alpha_of(settings: &Settings) -> u8 {
    ((settings.highlight_opacity * 2 + 15).clamp(30, 200)) as u8
}

fn target_rect(monitor: &MonitorGeom) -> RECT {
    let work = monitor.work;
    RECT {
        left: work.left,
        top: work.top,
        right: work.right.max(work.left + 1),
        bottom: work.bottom.max(work.top + 1),
    }
}

/// 是否需要改分层透明度。
fn needs_alpha(state: Option<&Applied>, alpha: u8) -> bool {
    state.map(|s| s.alpha) != Some(alpha)
}

/// 是否需要重新定位/显示。
fn needs_geometry(state: Option<&Applied>, rect: RECT, visible: bool) -> bool {
    !visible || state.map(|s| s.rect) != Some(rect)
}

/// 让覆盖层窗口以指定透明度显示在显示器工作区上，并立刻画好这一帧。
/// `content_changed` 为 false 且窗口已按当前参数显示时不再重画。
pub(super) fn show(hwnd: HWND, monitor: &MonitorGeom, settings: &Settings, content_changed: bool) {
    let alpha = alpha_of(settings);
    let rect = target_rect(monitor);
    let raw = hwnd.0 as isize;
    let state = applied()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&raw)
        .copied();
    // SAFETY: `hwnd` 是本模块创建的覆盖层窗口，也可能刚被销毁；这里只读可见性与几何，
    // 需要改的 `SetWindowPos` / `SetLayeredWindowAttributes` 都在同一块内按状态判断后调用。
    unsafe {
        let visible = IsWindowVisible(hwnd).as_bool();
        let alpha_changed = needs_alpha(state.as_ref(), alpha);
        let geometry_changed = needs_geometry(state.as_ref(), rect, visible);
        if alpha_changed {
            let _ = SetLayeredWindowAttributes(hwnd, KEY_COLOR, alpha, LWA_COLORKEY | LWA_ALPHA);
        }
        if geometry_changed {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        applied()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(raw, Applied { alpha, rect });
        if content_changed || alpha_changed || geometry_changed {
            // 同步补画：不把这一帧留给下一轮 WM_PAINT，避免显示与绘制之间的空窗
            let _ = RedrawWindow(
                Some(hwnd),
                None,
                None,
                RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOERASE,
            );
        }
    }
}

/// 窗口被隐藏后丢弃已应用状态，下次显示重新套用透明度与几何。
pub(super) fn forget(hwnd: HWND) {
    applied()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&(hwnd.0 as isize));
}

#[cfg(test)]
#[path = "overlay_present_tests.rs"]
mod tests;
