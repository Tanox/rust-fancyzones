//! 配置写互斥：Windows 用命名互斥量串行化托盘/面板/本体跨进程覆盖写；其它平台退化为进程内锁。

use std::io;

/// 写互斥守卫；`replace_verified` 持有，离开作用域自动释放，避免嵌套调用重复加锁。
pub(crate) struct WriteLock {
    #[cfg(windows)]
    handle: windows::Win32::Foundation::HANDLE,
    #[cfg(not(windows))]
    _guard: std::sync::MutexGuard<'static, ()>,
}

#[cfg(not(windows))]
static PROCESS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl WriteLock {
    pub(crate) fn acquire() -> io::Result<Self> {
        #[cfg(windows)]
        {
            use windows::core::PCWSTR;
            use windows::Win32::Foundation::{CloseHandle, WAIT_ABANDONED, WAIT_OBJECT_0};
            use windows::Win32::System::Threading::{
                CreateMutexW, ReleaseMutex, WaitForSingleObject,
            };

            let name = crate::platform::wide("Local\\FancyZonesConfigWrite");
            let handle = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr())) }
                .map_err(|e| io::Error::other(format!("创建配置写互斥量失败：{e}")))?;
            let wait = unsafe { WaitForSingleObject(handle, 5000) };
            if wait != WAIT_OBJECT_0 && wait != WAIT_ABANDONED {
                unsafe { CloseHandle(handle) };
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "等待配置写互斥量超时",
                ));
            }
            Ok(Self { handle })
        }
        #[cfg(not(windows))]
        {
            Ok(Self {
                _guard: PROCESS_LOCK.lock().unwrap_or_else(|e| e.into_inner()),
            })
        }
    }
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            use windows::Win32::Foundation::CloseHandle;
            use windows::Win32::System::Threading::ReleaseMutex;
            let _ = ReleaseMutex(self.handle);
            let _ = CloseHandle(self.handle);
        }
    }
}
