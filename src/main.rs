//! FancyZones 独立版外壳（Rust 重构版）：托盘宿主 + 设置面板 + 命令行。

#![windows_subsystem = "windows"]

mod applied;
mod applied_io;
mod cli;
mod cli_layout;
mod hotkey;
mod icon;
mod json_util;
mod keycode;
mod layout_parse;
mod layouts;
mod monitors;
mod platform;
mod shortcut;
mod store;
mod tray;
mod ui;
mod w32;
mod w32_types;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, ICC_WIN95_CLASSES,
    INITCOMMONCONTROLSEX,
};

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();

    if args.iter().any(|a| a.starts_with("--")) {
        // GUI 子系统进程从命令行调用时要挂到父进程控制台才看得见输出
        platform::setup_console();
        if cli::run(&args) {
            return;
        }
    }

    unsafe {
        let name = platform::wide("Local\\FancyZonesTray_SingleInstance");
        match CreateMutexW(None, true, PCWSTR(name.as_ptr())) {
            Ok(handle) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    return;
                }
                let _mutex = handle; // 句柄要活到进程结束，故意不关
            }
            Err(_) => return,
        }

        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_WIN95_CLASSES | ICC_LISTVIEW_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);
    }

    shortcut::init_com();
    tray::run(args.iter().any(|a| a == "--settings"));
}
