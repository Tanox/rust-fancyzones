//! 放大指针覆盖层用到的屏幕 DC 缓存：`UpdateLayeredWindow` 只需要一个屏幕 DC 作参考，
//! 动画期间每秒上百帧，不必每帧 `GetDC(None)` / `ReleaseDC(None)`。

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC, HDC};

/// 缓存的屏幕 DC（`0` 表示未获取）。
static SCREEN_DC: AtomicIsize = AtomicIsize::new(0);

/// 取缓存的屏幕 DC；首次调用时获取并留存，失败返回 `None`。
pub(super) fn screen_dc() -> Option<HDC> {
    let cached = SCREEN_DC.load(Ordering::Acquire);
    if cached != 0 {
        return Some(HDC(cached as *mut _));
    }
    // SAFETY: `None` 表示取整个屏幕的 DC，不涉及窗口句柄；得到的 HDC 存进 `SCREEN_DC`，
    // 由 `release()` 的 `swap(0)` 保证只归还一次。
    unsafe {
        let dc = GetDC(None::<HWND>);
        if dc.is_invalid() {
            return None;
        }
        SCREEN_DC.store(dc.0 as isize, Ordering::Release);
        Some(dc)
    }
}

/// 归还缓存的屏幕 DC（窗口隐藏或销毁时调用，进程存活期不再新增长期占用）。
pub(super) fn release() {
    let cached = SCREEN_DC.swap(0, Ordering::AcqRel);
    if cached != 0 {
        // SAFETY: `cached` 是刚被 `swap(0)` 换下来的、由本模块 `GetDC(None)` 取得的屏幕 DC，
        // 同一 HDC 只会走到这里一次，`None` 与取得时一致。
        unsafe {
            ReleaseDC(None::<HWND>, HDC(cached as *mut _));
        }
    }
}
