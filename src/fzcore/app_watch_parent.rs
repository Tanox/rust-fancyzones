//! 父进程守护：托盘退出后向本体主窗口线程投递 `WM_QUIT`。

use windows::Win32::Foundation::{CloseHandle, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};

/// 等待父进程句柄退出，随后请求本体主线程结束消息循环。
pub(super) fn spawn(pid: u32, thread: u32) {
    // SAFETY: `pid` / `thread` 都由启动方从自身进程与主线程取得；`OpenProcess` 的句柄在
    // 同一线程里 `CloseHandle` 收尾，父进程已退出时 `OpenProcess` 失败即跳过，不留悬垂句柄。
    std::thread::spawn(move || unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(handle, INFINITE);
            let _ = CloseHandle(handle);
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    });
}
