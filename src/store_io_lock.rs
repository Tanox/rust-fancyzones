//! 配置写互斥：Windows 用命名互斥量串行化托盘/面板/本体跨进程覆盖写；其它平台退化为进程内锁。
//!
//! 不变量：同一线程内可多次 `acquire()`（thread_local 深度计数），只有深度 0→1 时真正取系统锁，
//! 深度 1→0 时释放系统锁；跨线程/跨进程仍互斥（Windows 命名互斥量；非 Windows 的进程内 `Mutex`
//! 由 `PROCESS_LOCK` 提供，重入判断在它之前）。嵌套加锁（如 `with_write_lock` 内调
//! `write_verified` → `replace_verified`）不触碰系统锁，因此不会自锁也不会残留持有计数。

use std::cell::Cell;
use std::io;

thread_local! {
    /// 当前线程持有写互斥量的递归深度（0 = 未持有）。
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// 写互斥守卫；`replace_verified` / `with_write_lock` 持有，离开作用域自动释放。
pub(crate) struct WriteLock {
    /// 仅最外层（真正拿到系统锁的那一层）为 `true`；重入分支不持新句柄。
    #[cfg(windows)]
    held: bool,
    #[cfg(windows)]
    handle: windows::Win32::Foundation::HANDLE,
    /// 非 Windows 的进程内锁；重入分支为 `None`。
    #[cfg(not(windows))]
    guard: Option<std::sync::MutexGuard<'static, ()>>,
}

#[cfg(not(windows))]
static PROCESS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 跨进程互斥量名（托盘 / 面板 / 本体共用一把）。
#[cfg(windows)]
const MUTEX_NAME: &str = "Local\\FancyZonesConfigWrite";

/// 测试进程独占一把互斥量：同机的真实托盘/本体也在用 `MUTEX_NAME`，并行测试与它们抢同一把锁
/// 会偶发 5 秒超时（表现为 `store_io_tests` 随机 `Timeout`），加进程号即可隔离，生产路径不变。
#[cfg(all(windows, test))]
fn mutex_name() -> String {
    format!("{MUTEX_NAME}.test.{}", std::process::id())
}

#[cfg(all(windows, not(test)))]
fn mutex_name() -> String {
    MUTEX_NAME.to_string()
}

/// 取锁等待预算：生产 5 秒（托盘/面板不能因为另一实例卡住而无响应），测试 60 秒——
/// 测试里多条并发写叠加重载机器上的 `sync_all` 卡顿，5 秒预算会被判超时（`store_io_tests`
/// 曾约每 8 轮挂一次 `等待配置写互斥量超时`）。超时语义是「防挂死」，不是性能阈值。
#[cfg(windows)]
mod wait {
    #[cfg(test)]
    pub(super) const WAIT_MS: u32 = 60_000;
    #[cfg(not(test))]
    pub(super) const WAIT_MS: u32 = 5_000;
}
#[cfg(windows)]
use wait::WAIT_MS;

impl WriteLock {
    pub(crate) fn acquire() -> io::Result<Self> {
        // 线程内重入：只递增深度，不触碰系统锁（Windows/非 Windows 同一条路径）
        if DEPTH.with(|d| d.get()) > 0 {
            DEPTH.with(|d| d.set(d.get().saturating_add(1)));
            return Ok(Self::reentrant());
        }
        #[cfg(windows)]
        {
            use windows::core::PCWSTR;
            use windows::Win32::Foundation::{CloseHandle, WAIT_ABANDONED, WAIT_OBJECT_0};
            use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};

            let name = crate::platform::wide(&mutex_name());
            // SAFETY: 互斥量名宽串 `name` 是本帧局部量、活到调用返回；句柄创建成功后
            // 由 `MutexGuard` 在 `Drop` 里 `ReleaseMutex` + `CloseHandle` 释放一次。
            let handle = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr())) }
                .map_err(|e| io::Error::other(format!("创建配置写互斥量失败：{e}")))?;
            // SAFETY: `handle` 非空，等待期间由本帧独占；超时分支立即关句柄，不会泄漏。
            let wait = unsafe { WaitForSingleObject(handle, WAIT_MS) };
            if wait != WAIT_OBJECT_0 && wait != WAIT_ABANDONED {
                // SAFETY: 等待超时故未持有互斥量，只关句柄不 `ReleaseMutex`，避免释放未持有的锁。
                let _ = unsafe { CloseHandle(handle) };
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "等待配置写互斥量超时",
                ));
            }
            DEPTH.with(|d| d.set(1));
            Ok(Self { held: true, handle })
        }
        #[cfg(not(windows))]
        {
            let guard = PROCESS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            DEPTH.with(|d| d.set(1));
            Ok(Self { guard: Some(guard) })
        }
    }

    #[cfg(windows)]
    fn reentrant() -> Self {
        Self {
            held: false,
            handle: windows::Win32::Foundation::HANDLE(std::ptr::null_mut()),
        }
    }

    #[cfg(not(windows))]
    fn reentrant() -> Self {
        Self { guard: None }
    }
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        let depth = DEPTH.with(|d| d.get().saturating_sub(1));
        DEPTH.with(|d| d.set(depth));
        if depth > 0 {
            // 还有外层守卫：系统锁由最外层释放
            return;
        }
        #[cfg(windows)]
        if self.held {
            // SAFETY: `self.handle` 是本 `MutexGuard` 独占的互斥量句柄；先 `ReleaseMutex`
            // 再 `CloseHandle`，两者各执行一次，与创建处配对。
            unsafe {
                use windows::Win32::Foundation::CloseHandle;
                use windows::Win32::System::Threading::ReleaseMutex;
                let _ = ReleaseMutex(self.handle);
                let _ = CloseHandle(self.handle);
            }
        }
        #[cfg(not(windows))]
        {
            let _ = self.guard.take();
        }
    }
}
