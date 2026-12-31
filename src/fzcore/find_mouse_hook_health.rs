//! `WH_MOUSE_LL` 静默摘钩自愈：系统 `LowLevelHooksTimeout` 摘钩后 `HOOK != 0` 会误判为已装，
//! 这里用 `GetLastInputInfo` + 钩子最近采样时间与光标位置交叉验证，只在确有鼠标移动却没收到
//! 钩子回调时重装；仅在 `find_mouse` 开关开启期间由本体 400ms 周期计时器调用。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use windows::Win32::Foundation::POINT;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::TARGET;

/// 检测开关：`sync(true)` 打开，`sync(false)` / `shutdown()` 关闭，避免关闭后误重装。
static CHECK_ACTIVE: AtomicBool = AtomicBool::new(false);
/// 钩子最近一次收到 `WM_MOUSEMOVE` 的 `GetTickCount64` 值。
static LAST_MOUSE_TICK: AtomicU64 = AtomicU64::new(0);
/// 钩子最近一次看到的光标坐标（打包：高 32 位 `x`、低 32 位 `y`）。
static LAST_SEEN_POINT: AtomicU64 = AtomicU64::new(0);
/// 节流：避免每 400ms 都做系统查询与锁竞争。
static LAST_CHECK_TICK: AtomicU64 = AtomicU64::new(0);

/// 用户刚有输入的判定窗口（毫秒）。
const RECENT_INPUT_MS: u32 = 1500;
/// 钩子没有收到鼠标移动的判定窗口（毫秒）。
const STALE_MOUSE_MS: u32 = 1500;
/// 自愈检查最小间隔（毫秒）。
const CHECK_INTERVAL_MS: u64 = 600;

fn pack_point(x: i32, y: i32) -> u64 {
    ((x as u32 as u64) << 32) | y as u32 as u64
}

fn unpack_point(raw: u64) -> (i32, i32) {
    ((raw >> 32) as u32 as i32, raw as u32 as i32)
}

/// 钩子回调在每次 `WM_MOUSEMOVE` 更新采样时间与光标坐标（只写原子量）。
pub(in crate::fzcore) fn note_mouse_move(now_ms: u64, x: i32, y: i32) {
    LAST_MOUSE_TICK.store(now_ms, Ordering::Relaxed);
    LAST_SEEN_POINT.store(pack_point(x, y), Ordering::Relaxed);
}

/// 开关状态变化时启用/停止自愈检测。
pub(in crate::fzcore) fn set_check_active(active: bool) {
    CHECK_ACTIVE.store(active, Ordering::Release);
    if !active {
        LAST_MOUSE_TICK.store(0, Ordering::Release);
        LAST_SEEN_POINT.store(0, Ordering::Release);
        LAST_CHECK_TICK.store(0, Ordering::Release);
    }
}

/// 纯判定：32 位 tick 用 `wrapping_sub` 防回绕；光标确实变化才排除「仅键盘输入」误判。
fn hook_looks_detached(
    now32: u32,
    last_input32: u32,
    last_mouse32: u32,
    cursor_now: (i32, i32),
    cursor_seen: (i32, i32),
) -> bool {
    now32.wrapping_sub(last_input32) <= RECENT_INPUT_MS
        && now32.wrapping_sub(last_mouse32) > STALE_MOUSE_MS
        && cursor_now != cursor_seen
}

/// 本体周期计时器调用：摘钩则卸载残留句柄并重装、重置判定状态。
pub(in crate::fzcore) fn ensure_alive() {
    if !CHECK_ACTIVE.load(Ordering::Acquire) || !super::is_installed() {
        return;
    }
    let now64 = unsafe { GetTickCount64() };
    if now64.saturating_sub(LAST_CHECK_TICK.load(Ordering::Relaxed)) < CHECK_INTERVAL_MS {
        return;
    }
    LAST_CHECK_TICK.store(now64, Ordering::Relaxed);

    let mut input = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut input) }.as_bool() {
        return;
    }
    let mut pt = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut pt) }.is_err() {
        return;
    }
    let cursor_now = (pt.x, pt.y);
    let last_mouse = LAST_MOUSE_TICK.load(Ordering::Relaxed);
    if !hook_looks_detached(
        now64 as u32,
        input.dwTime,
        last_mouse as u32,
        cursor_now,
        unpack_point(LAST_SEEN_POINT.load(Ordering::Relaxed)),
    ) {
        return;
    }
    // 系统已静默摘钩：清掉假句柄、重装并重置判定状态
    super::uninstall();
    if let Some(host) = TARGET.get() {
        super::install(host);
    }
    note_mouse_move(now64, cursor_now.0, cursor_now.1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detached_hook_is_detected_with_recent_input_and_moved_cursor() {
        let now = 10_000u32;
        assert!(hook_looks_detached(
            now,
            now - 200,
            now - 2_000,
            (320, 180),
            (100, 180)
        ));
    }

    #[test]
    fn healthy_or_keyboard_only_or_idle_does_not_reinstall() {
        let now = 10_000u32;
        // 钩子持续收到鼠标移动
        assert!(!hook_looks_detached(
            now,
            now - 200,
            now - 100,
            (320, 180),
            (100, 180)
        ));
        // 最近输入来自键盘，光标并未移动
        assert!(!hook_looks_detached(
            now,
            now - 200,
            now - 2_000,
            (100, 180),
            (100, 180)
        ));
        // 长时间无人操作
        assert!(!hook_looks_detached(
            now,
            now - 10_000,
            now - 10_000,
            (320, 180),
            (100, 180)
        ));
    }

    #[test]
    fn tick_wraparound_uses_wrapping_sub() {
        let now = 100u32;
        assert!(hook_looks_detached(
            now,
            u32::MAX - 100,
            u32::MAX - 2_000,
            (50, 0),
            (10, 0)
        ));
    }

    #[test]
    fn check_active_toggle_resets_samples() {
        set_check_active(true);
        note_mouse_move(123, 7, 9);
        assert_eq!(LAST_MOUSE_TICK.load(Ordering::Relaxed), 123);
        assert_eq!(
            unpack_point(LAST_SEEN_POINT.load(Ordering::Relaxed)),
            (7, 9)
        );
        set_check_active(false);
        assert_eq!(LAST_MOUSE_TICK.load(Ordering::Relaxed), 0);
    }
}
