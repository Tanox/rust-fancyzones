//! 显示器旋转预览（对齐上游 `ShowMonitorRotationPreview`）：
//! 按住旋转和弦时在所有显示器上显示暗色底幕、窗口轮廓与显示器内容编号；
//! 期间按左右方向键排定一次 760ms 后的轮转，到点执行
//! `commands::rotate_windows_across_monitors` 并让内容编号随窗口一起轮转
//! （和弦仍按住则继续预览，否则收起）。

use std::sync::atomic::{AtomicBool, AtomicI8, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::atomic_hwnd::AtomicHwnd;

use super::overlay;
use super::settings::Settings;
use super::state;

/// 主窗口计时器 id（与 `TIMER_WATCH` / `TIMER_FLASH` 不冲突）。
pub(super) const TIMER_ROTATE: usize = 3;
/// 旋转提交延迟（对齐上游 `MonitorRotationCommitDelayMillis`）。
const COMMIT_MS: u32 = 760;

static HOST: AtomicHwnd = AtomicHwnd::new();
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// 待提交的旋转方向：0 无、1 顺时针（右方向键）、-1 逆时针（左方向键）。
static PENDING: AtomicI8 = AtomicI8::new(0);

/// 记录本体主窗口句柄（作为计时器宿主）。
pub(super) fn set_host(hwnd: HWND) {
    HOST.set(hwnd);
}

/// 预览是否正在显示。
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

fn kill_timer() {
    if let Some(host) = HOST.get() {
        // SAFETY: `host` 是主窗口句柄，`KillTimer` 只注销本模块注册的定时器 id；
        // 窗口已销毁时返回失败，此处忽略。
        unsafe {
            let _ = KillTimer(Some(host), TIMER_ROTATE);
        }
    }
}

/// 在所有显示器上显示旋转预览（窗口轮廓 + 显示器内容编号，不设自动收起计时器）。
pub fn show(settings: &Settings) {
    let monitors = super::commands::order_monitors(super::monitor::all());
    if monitors.is_empty() {
        return;
    }
    super::rotation_content::ensure(&monitors);
    let snapshots = super::rotation_outlines::collect_snapshots(settings);
    for m in &monitors {
        let number = super::rotation_content::number_of(m.handle, 1);
        let outlines = super::rotation_outlines::outlines_for(&snapshots, m.handle);
        overlay::show_preview(m, &outlines, number, settings);
    }
    ACTIVE.store(true, Ordering::Release);
}

/// 收起预览；有待提交的旋转时保留计时器（到点仍会执行轮转，对齐上游）。
pub fn hide() {
    overlay::hide_all();
    ACTIVE.store(false, Ordering::Release);
    if PENDING.load(Ordering::Acquire) == 0 {
        kill_timer();
    }
}

/// 首次请求返回 `true` 并记录方向；已有待提交旋转时返回 `false`（重复按键被吞掉但不改方向）。
fn claim(pending: &AtomicI8, reverse: bool) -> bool {
    let value = if reverse { -1 } else { 1 };
    pending
        .compare_exchange(0, value, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
}

/// 按住旋转和弦期间按下左右方向键：首次排定 760ms 后提交，后续按键忽略。
pub fn request_rotate(settings: &Settings, reverse: bool) {
    if !claim(&PENDING, reverse) {
        return;
    }
    show(settings);
    let Some(host) = HOST.get() else {
        PENDING.store(0, Ordering::Release);
        return;
    };
    // SAFETY: `host` 是主窗口句柄；`None` 回调表示按 `WM_TIMER` 投递给该窗口，
    // 定时器由 `kill_timer` 或窗口销毁回收。
    unsafe {
        if SetTimer(Some(host), TIMER_ROTATE, COMMIT_MS, None) == 0 {
            PENDING.store(0, Ordering::Release);
        }
    }
}

/// 松开按键：和弦不再成立时收起预览。
pub fn on_key_up(mods: u32) {
    if !is_active() {
        return;
    }
    let snap = state::hook_snapshot();
    if !super::keyboard::rotation_chord_down(&snap.settings, mods) {
        hide();
    }
}

/// 提交计时器到点：执行一次轮转；和弦仍按住则刷新预览，否则收起。
pub fn on_timer() {
    kill_timer();
    let pending = PENDING.swap(0, Ordering::AcqRel);
    if pending == 0 {
        return;
    }
    let reverse = pending < 0;
    super::commands::rotate_windows_across_monitors(reverse);
    // 内容编号随窗口一起转到目标显示器（对齐上游 RotateMonitorRotationContentNumbers）
    let monitors = super::commands::order_monitors(super::monitor::all());
    super::rotation_content::rotate(&monitors, reverse);
    let settings = state::with(|s| s.settings.clone());
    if super::keyboard::rotation_chord_active(&settings) {
        show(&settings);
    } else {
        hide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_request_claims_direction_and_repeats_are_ignored() {
        let pending = AtomicI8::new(0);
        assert!(claim(&pending, false));
        assert_eq!(pending.load(Ordering::Acquire), 1);
        assert!(!claim(&pending, true));
        assert_eq!(pending.load(Ordering::Acquire), 1);
        pending.store(0, Ordering::Release);
        assert!(claim(&pending, true));
        assert_eq!(pending.load(Ordering::Acquire), -1);
    }
}
