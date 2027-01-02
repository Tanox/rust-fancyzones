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
    // SAFETY: class_w 是本栈帧持有的 NUL 结尾宽串；FindWindowW 只读它，返回句柄随后再做映像校验。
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
    // SAFETY: 只写本栈帧的 pid 变量；hwnd 无效时 API 不写它，pid 保持 0 按「是自己」处理。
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
    // SAFETY: 同 owned_by_self：只写本栈帧的 pid 变量，hwnd 来自 hwnd_by_class 且已校验非空。
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != 0 {
            pids.push(pid);
        }
    }
    pids
}

/// 返回可执行文件位于 `dir` 内的同名进程号（含没有窗口的本体/编辑器实例）。
/// 覆盖安装前用它确认安装目录已经「干净」，否则被占用的 exe 无法原地替换。
pub fn pids_in_dir(name: &str, dir: &Path) -> Vec<u32> {
    let target = super::canonical_clean(dir);
    super::pids_by_name(name)
        .into_iter()
        .filter(|pid| in_dir(*pid, &target))
        .collect()
}

fn in_dir(pid: u32, target: &Path) -> bool {
    super::process_image_path(pid)
        .and_then(|image| image.parent().map(super::canonical_clean))
        .map(|parent| super::same_path(&parent, target))
        .unwrap_or(false)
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
