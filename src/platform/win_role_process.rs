//! 按窗口类识别同映像的不同角色（托盘 / 本体 / 编辑器共用一枚 `rust-fancyzones.exe`）。
//! 本体隐藏窗口与编辑器主窗口都是顶层窗口，即使不可见也能被 `FindWindowW` 找到。

use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};

/// 返回指定窗口类当前顶层窗口句柄（未运行时为 `None`）。
pub fn hwnd_by_class(class: &str) -> Option<HWND> {
    let class_w = super::wide(class);
    unsafe {
        let hwnd = FindWindowW(PCWSTR(class_w.as_ptr()), PCWSTR::null()).ok()?;
        (!hwnd.0.is_null()).then_some(hwnd)
    }
}

/// 返回指定窗口类当前实例的进程号（单实例角色至多一个，未运行时为空）。
pub fn pids_by_class(class: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    let Some(hwnd) = hwnd_by_class(class) else {
        return pids;
    };
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != 0 {
            pids.push(pid);
        }
    }
    pids
}

/// 结束指定窗口类、且可执行文件位于 `dir` 内的进程（避免误伤其它目录的副本）。
pub fn kill_class_in_dir(class: &str, dir: &Path) {
    let target = super::canonical_clean(dir);
    for pid in pids_by_class(class) {
        super::kill_pid_in_dir(pid, &target);
    }
}
