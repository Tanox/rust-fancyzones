//! 寻找鼠标指针动画的逐帧计时器启停。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::{HOST, TIMER_FIND_MOUSE};

/// 帧间隔（毫秒，约 60fps）。
const FRAME_MS: u32 = 16;

pub(super) fn start() {
    let Some(host) = HOST.get() else {
        return;
    };
    // 同一个 id 重复调用只会重置间隔，不会累积多个计时器
    unsafe {
        let _ = SetTimer(Some(host), TIMER_FIND_MOUSE, FRAME_MS, None);
    }
}

pub(super) fn stop() {
    let Some(host) = HOST.get() else {
        return;
    };
    unsafe {
        let _ = KillTimer(Some(host), TIMER_FIND_MOUSE);
    }
}
