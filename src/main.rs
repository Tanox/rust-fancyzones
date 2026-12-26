//! FancyZones 独立版外壳（Rust 重构版）：托盘宿主 + 设置面板 + 命令行。
//!
//! 平台分层：`platform` 提供各平台基础能力，`backend` 定义窗口布局后端接口。
//! 配置读写、热键、布局解析与 CLI 跨平台共享；Windows 走 Win32 外壳 + FancyZones 本体，
//! macOS/Linux 只有共享核心与平台骨架（原生 UI 与窗口后端待实现）。

#![cfg_attr(windows, windows_subsystem = "windows")]

mod backend;
mod platform;

#[cfg(not(windows))]
mod cross_platform;

// 跨平台共享核心
mod applied_io;
mod cli;
mod cli_layout;
mod hotkey;
mod ids;
mod json_util;
mod keycode;
mod layout_assignments;
mod layout_parse;
mod layouts;
mod store;
mod update;
#[cfg(windows)]
mod update_progress;
#[cfg(windows)]
mod update_ui;
mod zone_geometry;

// macOS 原生实现（AppKit 托盘/面板、Accessibility/Quartz 显示与吸附）
#[cfg(target_os = "macos")]
mod macos;

// Windows 专属实现
#[cfg(windows)]
mod applied;
#[cfg(windows)]
mod hotkey_probe;
#[cfg(windows)]
mod i18n;
#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod layout_apply;
#[cfg(windows)]
mod monitors;
#[cfg(windows)]
mod shortcut;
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
        InitCommonControlsEx, ICC_LISTVIEW_CLASSES, ICC_PROGRESS_CLASS, ICC_STANDARD_CLASSES,
        ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX,
    };

    // 更新助手必须在单实例互斥量之前处理：旧托盘此时还活着，不能因互斥量直接退出
    if args.iter().any(|a| a == "--apply-update") {
        platform::setup_console();
        std::process::exit(update::install_win::helper_main(args));
    }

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
            dwICC: ICC_STANDARD_CLASSES
                | ICC_WIN95_CLASSES
                | ICC_LISTVIEW_CLASSES
                | ICC_PROGRESS_CLASS,
        };
        let _ = InitCommonControlsEx(&icc);
    }

    shortcut::init_com();
    tray::run(args.iter().any(|a| a == "--settings"));
}
