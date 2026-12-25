//! FancyZones 独立版外壳（Rust 重构版）：托盘宿主 + 设置面板 + 命令行。
//!
//! 平台分层：`platform` 提供各平台基础能力，`backend` 定义窗口布局后端接口。
//! Windows 走现有 Win32 外壳 + FancyZones 本体；macOS/Linux 目前只有骨架入口。

#![cfg_attr(windows, windows_subsystem = "windows")]

mod backend;
mod platform;

#[cfg(not(windows))]
mod cross_platform;

#[cfg(windows)]
mod applied;
#[cfg(windows)]
mod applied_io;
#[cfg(windows)]
mod cli;
#[cfg(windows)]
mod cli_layout;
#[cfg(windows)]
mod hotkey;
#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod json_util;
#[cfg(windows)]
mod keycode;
#[cfg(windows)]
mod layout_parse;
#[cfg(windows)]
mod layouts;
#[cfg(windows)]
mod monitors;
#[cfg(windows)]
mod shortcut;
#[cfg(windows)]
mod store;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod w32;
#[cfg(windows)]
mod w32_types;

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();

    #[cfg(windows)]
    windows_entry(&args);
    #[cfg(not(windows))]
    cross_platform::run(&args);
}

#[cfg(windows)]
fn windows_entry(args: &[String]) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::*;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::Controls::{
        InitCommonControlsEx, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, ICC_WIN95_CLASSES,
        INITCOMMONCONTROLSEX,
    };

    if args.iter().any(|a| a.starts_with("--")) {
        // GUI 子系统进程从命令行调用时要挂到父进程控制台才看得见输出
        platform::setup_console();
        if cli::run(args) {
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
