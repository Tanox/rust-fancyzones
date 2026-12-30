//! 原子 HWND 槽：`HWND` 不是 `Send`/`Sync`，各模块统一用 `isize` 静态存储的封装。
//!
//! 写入用 `Release`、读取用 `Acquire`；`get()` 额外做 `IsWindow` 校验（已销毁窗口视为不存在），
//! 钩子回调 / 通知热路径用 `get_unchecked()` 避免额外系统调用。

use core::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::IsWindow;

/// HWND 原子槽（0 表示无窗口）。
pub(crate) struct AtomicHwnd(AtomicIsize);

impl AtomicHwnd {
    /// 新建空槽（0）。
    pub(crate) const fn new() -> Self {
        Self(AtomicIsize::new(0))
    }

    /// 存入窗口句柄。
    pub(crate) fn set(&self, hwnd: HWND) {
        self.0.store(hwnd.0 as isize, Ordering::Release);
    }

    /// 清空槽位。
    pub(crate) fn clear(&self) {
        self.0.store(0, Ordering::Release);
    }

    /// 原值（不做有效性校验；0 即无效 `HWND`）。
    pub(crate) fn raw(&self) -> HWND {
        HWND(self.0.load(Ordering::Acquire) as *mut c_void)
    }

    /// 有效窗口句柄：非 0 且 `IsWindow` 为真。
    pub(crate) fn get(&self) -> Option<HWND> {
        let hwnd = self.get_unchecked()?;
        // SAFETY: IsWindow 接受任意 HWND，已销毁或伪造的句柄只会返回 false。
        let alive = unsafe { IsWindow(Some(hwnd)).as_bool() };
        alive.then_some(hwnd)
    }

    /// 非 0 即返回（热路径/钩子回调内不额外做系统调用）。
    pub(crate) fn get_unchecked(&self) -> Option<HWND> {
        let raw = self.0.load(Ordering::Acquire);
        (raw != 0).then_some(HWND(raw as *mut c_void))
    }
}

#[cfg(test)]
#[path = "atomic_hwnd_tests.rs"]
mod tests;
