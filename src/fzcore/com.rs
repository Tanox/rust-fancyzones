//! 按线程惰性初始化 COM（STA），供虚拟桌面与窗口属性存储查询使用。

use std::cell::Cell;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

thread_local! {
    static INITIALIZED: Cell<bool> = const { Cell::new(false) };
}

/// 每个线程只尝试一次；失败（如套间模式冲突）时忽略，由调用方按 API 错误兜底。
pub fn ensure() {
    INITIALIZED.with(|done| {
        if !done.get() {
            done.set(true);
            // SAFETY: 首参 `None` 表示「按当前线程初始化」，不传任何指针；返回值当场丢弃，
            // 失败（线程已以别的套间模式初始化）由调用方按 API 错误兜底。
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        }
    });
}
