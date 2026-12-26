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

pub fn kill_by_name(name: &str) {
    for pid in pids_by_name(name) {
        unsafe {
            let access = PROCESS_ACCESS_RIGHTS(PROCESS_TERMINATE.0 | SYNCHRONIZE.0);
            if let Ok(handle) = OpenProcess(access, false, pid) {
                let _ = TerminateProcess(handle, 1);
                let _ = WaitForSingleObject(handle, 3000);
                let _ = CloseHandle(handle);
            }
        }
    }
}

pub fn shell_open(file: &str, work_dir: Option<&str>) -> bool {
    let file_w = super::wide(file);
    let dir_w = work_dir.map(super::wide);
    unsafe {
        let result = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(file_w.as_ptr()),
            PCWSTR::null(),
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
    unsafe {
        match SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None) {
            Ok(ptr) => {
                let text = pwstr_to_string(ptr);
                CoTaskMemFree(Some(ptr.0 as *const c_void));
                text
            }
            Err(_) => String::new(),
        }
    }
}

pub fn pwstr_to_string(ptr: PWSTR) -> String {
    if ptr.0.is_null() {
        return String::new();
    }
    let mut len = 0usize;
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
