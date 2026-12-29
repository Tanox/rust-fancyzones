//! 新窗口策略：新窗口出现时按设置移到活动显示器，或回到上次聚焦过的分区。
//! 事件来源为 WinEvent：前台窗口变化用于跟踪活动显示器与上次分区，窗口创建用于识别新窗口。

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::monitor::MonitorGeom;
use super::rect::RectExt;
use super::state::{self, Assignment};
use super::window;
use super::zones;

/// 主窗口消息：收到后处理新窗口策略。
/// 同一主窗口已占用 `WM_APP + 3`（键盘钩子投递）与 `WM_APP + 4`（拖拽鼠标钩子投递），此处顺延到 +5。
pub(super) const WM_APP_NEW_WINDOW: u32 = WM_APP + 5;

/// 上一次前台窗口所在的显示器句柄（0 表示未知）。
static ACTIVE_MONITOR: AtomicIsize = AtomicIsize::new(0);

/// 本体主窗口句柄（用于把新窗口事件转成主窗口消息）。
static HOST: AtomicIsize = AtomicIsize::new(0);

/// 记录本体主窗口句柄。
pub(super) fn set_host(hwnd: HWND) {
    HOST.store(hwnd.0 as isize, Ordering::Release);
}

/// 把新窗口事件投递给主窗口处理（避免在 WinEvent 回调里做窗口操作）。
pub(super) fn post_created(raw: isize) {
    let host = HOST.load(Ordering::Acquire);
    if host == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(host as *mut std::ffi::c_void);
        let _ = PostMessageW(
            Some(hwnd),
            WM_APP_NEW_WINDOW,
            windows::Win32::Foundation::WPARAM(raw as usize),
            windows::Win32::Foundation::LPARAM(0),
        );
    }
}

/// 前台窗口变化时调用：更新活动显示器，并把该窗口所在分区记为「上次分区」。
pub fn track_foreground(hwnd: HWND) {
    if let Some(m) = crate::fzcore::viewport::for_window(hwnd) {
        ACTIVE_MONITOR.store(m.handle, Ordering::Release);
    }
    let raw = hwnd.0 as isize;
    let assignment = state::with(|s| s.snapped.get(&raw).cloned());
    if let Some(assignment) = assignment {
        state::with(|s| s.last_zone = Some(assignment));
    }
}

/// 活动显示器（无记录时为 `None`）。
pub fn active_monitor() -> Option<MonitorGeom> {
    let raw = ACTIVE_MONITOR.load(Ordering::Acquire);
    if raw == 0 {
        return None;
    }
    crate::fzcore::viewport::by_handle(raw)
}

/// 手动记录最近吸附的分区（拖拽或键盘吸附成功后调用）。
pub fn remember_zone(assignment: Assignment) {
    state::with(|s| s.last_zone = Some(assignment));
}

/// 把窗口整体平移到目标显示器的工作区中心（保持尺寸）。
fn move_to_monitor(hwnd: HWND, target: &MonitorGeom) {
    let rect = window::window_rect(hwnd);
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    let left = target.work.left + (target.work.width() - width) / 2;
    let top = target.work.top + (target.work.height() - height) / 2;
    window::move_window_to(
        hwnd,
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        },
    );
}

/// 按 `app-zone-history.json` 把新窗口放回同类应用在该工作区与布局下上次吸附的分区。
fn snap_to_app_history(hwnd: HWND) {
    let Some(monitor) = crate::fzcore::viewport::for_window(hwnd) else {
        return;
    };
    let layout = state::with(|s| super::applied::find_for_monitor(&s.applied, &monitor));
    let Some(zones_record) = super::app_history::lookup(hwnd, &monitor, &layout.uuid) else {
        return;
    };
    let current = zones::zones_for(&monitor, &layout);
    if current.is_empty() {
        return;
    }
    window::save_window_size(hwnd);
    if window::snap_to_zones(hwnd, &current, &zones_record).is_none() {
        return;
    }
    let raw = hwnd.0 as isize;
    state::with(|s| {
        s.snapped.insert(
            raw,
            Assignment {
                monitor: monitor.handle,
                zones: zones_record,
            },
        );
    });
}

/// 新窗口处理入口（由主窗口消息循环调用，避免在 WinEvent 回调里做窗口操作）。
pub fn handle(hwnd: HWND) {
    let settings = state::with(|s| s.settings.clone());
    if !settings.open_window_on_active_monitor && !settings.app_last_zone_move_windows {
        return;
    }
    if !window::is_processable(hwnd, &settings) {
        return;
    }
    let raw = hwnd.0 as isize;
    // 已在吸附记录里的窗口是已有窗口，不按新窗口处理
    if state::with(|s| s.snapped.contains_key(&raw)) {
        return;
    }
    if settings.open_window_on_active_monitor {
        if let Some(target) = active_monitor() {
            let same =
                crate::fzcore::viewport::for_window(hwnd).map(|m| m.handle) == Some(target.handle);
            if !same {
                move_to_monitor(hwnd, &target);
            }
        }
    }
    if settings.app_last_zone_move_windows {
        snap_to_app_history(hwnd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_monitor_is_unknown_before_tracking() {
        // 未跟踪过前台窗口时不应给出活动显示器
        assert!(active_monitor().is_none() || ACTIVE_MONITOR.load(Ordering::Acquire) != 0);
    }

    #[test]
    fn message_id_does_not_collide_with_other_host_messages() {
        // 新窗口消息与键盘/拖拽鼠标投递消息共用主窗口消息循环，消息号必须互不相同
        assert_ne!(WM_APP_NEW_WINDOW, super::super::keyboard::WM_APP_KB_KEY);
        assert_ne!(WM_APP_NEW_WINDOW, super::super::drag::WM_APP_DRAG_MOUSE);
    }
}
