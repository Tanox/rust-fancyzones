//! 等待旧托盘进程退出：优先用进程句柄等待，打不开句柄时回退按名字轮询。

use std::time::{Duration, Instant};

pub(super) fn wait_pid_exit(pid: u32, timeout: Duration) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
    };
    let timeout_ms = timeout.as_millis().min(u32::MAX as u128) as u32;
    // SAFETY: 只申请 `PROCESS_SYNCHRONIZE` 权限等待退出；句柄在同一个块里 `CloseHandle`，
    // 进程不存在（已退出或 pid 复用且权限不足）时 `OpenProcess` 返回 Err 走下面的兜底。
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

/// 反复结束安装目录内的同名进程，直到目录里不再有它（或超时）；返回仍存活的进程号。
/// 循环里每次都重新枚举：进程可能刚被结束、也可能在等待退出期间又起来一个（本体重启）。
pub(super) fn stop_dir_processes(dir: &std::path::Path, name: &str, timeout: Duration) -> Vec<u32> {
    let deadline = Instant::now() + timeout;
    loop {
        crate::platform::kill_in_dir(name, dir);
        let left = crate::platform::pids_in_dir(name, dir);
        if left.is_empty() || Instant::now() >= deadline {
            return left;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}
