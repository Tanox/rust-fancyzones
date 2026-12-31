//! 等待旧托盘进程退出：优先用进程句柄等待，打不开句柄时回退按名字轮询。

use std::time::{Duration, Instant};

pub(super) fn wait_pid_exit(pid: u32, timeout: Duration) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
    };
    let timeout_ms = timeout.as_millis().min(u32::MAX as u128) as u32;
    unsafe {
        // 用真实进程句柄等待退出，避免按进程名快照误判（快照失败/PID 复用）
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(handle, timeout_ms);
            let _ = CloseHandle(handle);
            return;
        }
    }
    // 打不开句柄（权限不足或进程已退出）时回退轮询
    let start = Instant::now();
    while start.elapsed() < timeout {
        if !crate::platform::pids_by_name("rust-fancyzones").contains(&pid) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
