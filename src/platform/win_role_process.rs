//! 按窗口类识别同映像的不同角色（托盘 / 本体 / 编辑器共用一枚 `rust-fancyzones.exe`）。
//! 本体隐藏窗口与编辑器主窗口都是顶层窗口，即使不可见也能被 `FindWindowW` 找到。
//!
//! 窗口类名可被同用户的任意进程占用（`RegisterClassW` 不校验归属），而钩子会把按键与
//! 光标事件通过 `WM_APP` 消息投到「同名类」的窗口上。因此按类取窗口时校验归属进程的
//! 可执行文件必须是本程序本身，冒充者一律视为未运行。

use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};

/// 返回指定窗口类当前顶层窗口句柄（未运行或窗口属于其它映像时为 `None`）。
pub fn hwnd_by_class(class: &str) -> Option<HWND> {
    let class_w = super::wide(class);
    unsafe {
        let hwnd = FindWindowW(PCWSTR(class_w.as_ptr()), PCWSTR::null()).ok()?;
        if hwnd.0.is_null() || !owned_by_self(hwnd) {
            return None;
        }
        Some(hwnd)
    }
}

/// 窗口所属进程的映像是否为本程序。查不到映像（权限不足等）时按「是自己」处理，
/// 免得在提权/降权组合下把真实存在的本体误判成缺席而再起一个实例。
fn owned_by_self(hwnd: HWND) -> bool {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == 0 {
        return true;
    }
    let image = super::process_image_path(pid).map(|p| super::canonical_clean(&p));
    image_accepted(image.as_deref(), own_image().as_deref())
}

fn own_image() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .map(|p| super::canonical_clean(&p))
}

fn image_accepted(image: Option<&Path>, own: Option<&Path>) -> bool {
    match (image, own) {
        (Some(image), Some(own)) => super::same_path(image, own),
        _ => true,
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

#[cfg(test)]
#[path = "win_role_process_tests.rs"]
mod tests;
