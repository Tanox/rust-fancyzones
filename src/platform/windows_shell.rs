//! Win32 进程、Shell 与路径辅助。

use std::ffi::c_void;

use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform::exe_name_matches;

use super::from_wide;

pub fn pids_by_name(name: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    // SAFETY: 快照句柄用完即关；PROCESSENTRY32W 的 dwSize 已填好，枚举 API 只写该缓冲区。
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return pids;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            // szExeFile 带 `.exe`，调用方通常传不带扩展名的进程名
            if exe_name_matches(&from_wide(&entry.szExeFile), name) {
                pids.push(entry.th32ProcessID);
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    pids
}

/// 只结束可执行文件位于 `dir` 内的同名进程（避免全局强杀误伤其它目录的实例）。
pub fn kill_in_dir(name: &str, dir: &std::path::Path) {
    let target = canonical_clean(dir);
    for pid in pids_by_name(name) {
        kill_pid_in_dir(pid, &target);
    }
}

/// 结束指定进程，但仅当其可执行文件位于已规范化的 `target` 目录内。
pub fn kill_pid_in_dir(pid: u32, target: &std::path::Path) {
    let Some(image) = process_image_path(pid) else {
        return;
    };
    let Some(parent) = image.parent() else {
        return;
    };
    if !same_path(&canonical_clean(parent), target) {
        return;
    }
    // SAFETY: pid 已确认映像在目标目录内；句柄用完即 CloseHandle，失败分支无需额外清理。
    unsafe {
        let access = PROCESS_ACCESS_RIGHTS(PROCESS_TERMINATE.0 | SYNCHRONIZE.0);
        if let Ok(handle) = OpenProcess(access, false, pid) {
            let _ = TerminateProcess(handle, 1);
            let _ = WaitForSingleObject(handle, 3000);
            let _ = CloseHandle(handle);
        }
    }
}

pub(crate) fn process_image_path(pid: u32) -> Option<std::path::PathBuf> {
    // SAFETY: buf 为 1024 个 u16 栈缓冲、len 初值为容量，API 只在 len 内写；句柄两路都关闭。
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if ok.is_ok() && len > 0 {
            Some(std::path::PathBuf::from(String::from_utf16_lossy(
                &buf[..len as usize],
            )))
        } else {
            None
        }
    }
}

/// 去掉 Windows `\\?\` 扩展前缀。
pub fn strip_verbatim(path: std::path::PathBuf) -> std::path::PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) => std::path::PathBuf::from(rest),
        None => path,
    }
}

/// 规范化路径并去掉 Windows `\\?\` 扩展前缀，便于比较。
pub fn canonical_clean(path: &std::path::Path) -> std::path::PathBuf {
    let canon = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    strip_verbatim(canon)
}

/// 路径比较（Windows 盘符与目录大小写不敏感）。
pub fn same_path(a: &std::path::Path, b: &std::path::Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}

pub fn shell_open(file: &str, work_dir: Option<&str>) -> bool {
    shell_exec(file, None, work_dir)
}

/// 带命令行参数启动程序（参数按 Windows 命令行规则由调用方自行拼接引号）。
pub fn shell_open_args(file: &str, args: &str, work_dir: Option<&str>) -> bool {
    shell_exec(file, Some(args), work_dir)
}

fn shell_exec(file: &str, args: Option<&str>, work_dir: Option<&str>) -> bool {
    let file_w = super::wide(file);
    let args_w = args.map(super::wide);
    let dir_w = work_dir.map(super::wide);
    // SAFETY: 三个宽串都在本栈帧持有且以 NUL 结尾；缺省参数传 PCWSTR::null()，API 允许。
    unsafe {
        let result = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(file_w.as_ptr()),
            args_w
                .as_ref()
                .map(|a| PCWSTR(a.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            dir_w
                .as_ref()
                .map(|d| PCWSTR(d.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            SW_SHOWNORMAL,
        );
        result.0 as isize > 32
    }
}

pub fn startup_dir() -> String {
    // SAFETY: 成功时返回 COM 分配的 PWSTR，立刻转 String 并由 take_pwstr_string 释放。
    unsafe {
        match SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None) {
            Ok(ptr) => take_pwstr_string(ptr),
            Err(_) => String::new(),
        }
    }
}

/// 读取由 COM（`CoTaskMemAlloc`）分配的 `PWSTR` 并立即释放，避免每次 Shell 调用泄漏。
pub fn take_pwstr_string(ptr: PWSTR) -> String {
    let text = pwstr_to_string(ptr);
    // SAFETY: 这里的指针只可能来自 COM 分配（SHGetKnownFolderPath 一类的 API），且只释放这一次，不留副本。
    unsafe { CoTaskMemFree(Some(ptr.0 as *const c_void)) };
    text
}

pub fn pwstr_to_string(ptr: PWSTR) -> String {
    if ptr.0.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    // SAFETY: 调用方保证 ptr 是 NUL 结尾宽串；只读到第一个 0 之前，切片不越界。
    unsafe {
        while *ptr.0.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr.0, len))
    }
}

/// 程序自己所在目录（不依赖当前工作目录）。
pub fn exe_dir() -> String {
    let mut buf = [0u16; 1024];
    // SAFETY: buf 为 1024 个 u16 栈缓冲，API 只写缓冲内并返回实际长度，按该长度切片不越界。
    unsafe {
        let len = GetModuleFileNameW(None, &mut buf) as usize;
        if len == 0 {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len]);
        match std::path::Path::new(&path).parent() {
            Some(parent) => parent.to_string_lossy().to_string(),
            None => String::new(),
        }
    }
}
