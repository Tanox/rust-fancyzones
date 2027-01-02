//! 布局切换后闪现分区：短暂显示各显示器当前生效的分区，随后自动隐藏。
//! 用本体主窗口的计时器收尾，避免额外的消息窗口。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::atomic_hwnd::AtomicHwnd;

use super::overlay;
use super::settings::Settings;
use super::state;
use super::zones;

/// 主窗口计时器 id：到时收起闪现的分区。
pub(super) const TIMER_FLASH: usize = 2;
/// 闪现持续时长（毫秒）。
const FLASH_MS: u32 = 800;

static HOST: AtomicHwnd = AtomicHwnd::new();

/// 记录本体主窗口句柄（作为计时器宿主）。
pub(super) fn set_host(hwnd: HWND) {
    HOST.set(hwnd);
}

/// 是否需要闪现分区：仅在「快速布局切换」开启且「切换时闪现分区」开启时闪现。
pub(super) fn should_flash(quick_switch: bool, flash_enabled: bool) -> bool {
    quick_switch && flash_enabled
}

/// 闪现各显示器当前生效的分区，并在 `FLASH_MS` 毫秒后自动隐藏。
pub fn show_zones(settings: &Settings) {
    for m in super::viewport::all() {
        let layout = state::with(|s| super::applied::find_for_monitor(&s.applied, &m));
        let current = zones::zones_for(&m, &layout);
        if current.is_empty() {
            continue;
        }
        overlay::show_for(&m, &current, &[], settings);
    }
    let Some(host) = HOST.get() else {
        return;
    };
    // SAFETY: `host` 为本进程本体主窗口（`set_host` 只在启动时写一次）；回调为 `None`，
    // 到点只投递 `WM_TIMER`，不跨进程。
    unsafe {
        let _ = SetTimer(Some(host), TIMER_FLASH, FLASH_MS, None);
    }
}

/// 计时器到点：收起闪现的分区覆盖层。
pub(super) fn on_timer() {
    overlay::hide_all();
    let Some(host) = HOST.get() else {
        return;
    };
    // SAFETY: 同上，按固定 id 撤销本窗口计时器；窗口已销毁时只返回失败。
    unsafe {
        let _ = KillTimer(Some(host), TIMER_FLASH);
    }
}

#[cfg(test)]
mod tests {
    use super::should_flash;

    #[test]
    fn flash_requires_both_switches() {
        assert!(should_flash(true, true));
        assert!(!should_flash(true, false));
        assert!(!should_flash(false, true));
        assert!(!should_flash(false, false));
    }
}
