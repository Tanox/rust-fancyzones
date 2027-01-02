//! 寻找鼠标指针动画的逐帧计时器启停。

use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::{HOST, TIMER_FIND_MOUSE};

/// 帧间隔（毫秒，约 60fps）。
const FRAME_MS: u32 = 16;

pub(super) fn start() {
    let Some(host) = HOST.get() else {
        return;
    };
    // 同一个 id 重复调用只会重置间隔，不会累积多个计时器
    // SAFETY: `host` 是本进程本体主窗口（`HOST` 只在本进程写）；计时器回调为 `None`，
    // 到点只往该窗口投递 `WM_TIMER`，不跨进程。
    unsafe {
        let _ = SetTimer(Some(host), TIMER_FIND_MOUSE, FRAME_MS, None);
    }
}

pub(super) fn stop() {
    let Some(host) = HOST.get() else {
        return;
    };
    // SAFETY: 同上，`host` 为本进程主窗口；`KillTimer` 只按 id 撤销计时器，
    // 窗口已销毁时返回失败、无副作用。
    unsafe {
        let _ = KillTimer(Some(host), TIMER_FIND_MOUSE);
    }
}
