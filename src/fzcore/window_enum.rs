//! 顶层窗口枚举：`EnumWindows` 收集回调的单一实现（原先散在各处 5 份逐字相同的拷贝）。

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

/// `EnumWindows` 回调：把窗口句柄追加进 `data` 指向的 `Vec<HWND>`，从不中止枚举。
unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
    // SAFETY: 调用方 `top_level_windows` 传入的 `data` 指向本函数栈上存活的可变 `Vec<HWND>`，
    // `EnumWindows` 在同线程同步回调，不存在并发访问。
    let list = &mut *(data.0 as *mut Vec<HWND>);
    list.push(hwnd);
    BOOL(1)
}

/// 全部顶层窗口句柄（含不可见窗口），顺序由系统的 `EnumWindows` 决定。
pub(crate) fn top_level_windows() -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    // SAFETY: `list` 在调用期间存活，回调只对它执行 `push`。
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize));
    }
    list
}
