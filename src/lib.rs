//! rust-fancyzones共享库：托盘外壳、设置面板、更新与本体（Rust 重构版）。
//!
//! 平台分层：`platform` 提供各平台基础能力，`backend` 定义窗口布局后端接口。
//! 配置读写、热键、布局解析与 CLI 跨平台共享；Windows 走 Win32 外壳 + rust-fancyzones 本体，
//! macOS/Linux 只有共享核心与平台骨架（原生 UI 与窗口后端待实现）。
//! 三个二进制入口（`rust-fancyzones`、`rust-fancyzones-core` 与 `rust-fancyzones-editor`）均通过本库复用同一份模块。

mod backend;
mod entry;
mod platform;
#[cfg(windows)]
mod reentry;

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
mod settings_keys;
mod store;
mod update;
#[cfg(windows)]
mod update_progress;
#[cfg(windows)]
mod update_ui;
// 分区几何：Windows 本体与 macOS 后端共用，Linux 暂无消费者，
// 全平台编译会让整模块在 Linux 下变成死代码并让 clippy -D warnings 失败。
#[cfg(any(windows, target_os = "macos"))]
mod zone_geometry;

// macOS 原生实现（AppKit 托盘/面板、Accessibility/Quartz 显示与吸附）
#[cfg(target_os = "macos")]
mod macos;

// Windows 专属实现
#[cfg(windows)]
mod applied;
#[cfg(windows)]
mod editor;
#[cfg(windows)]
pub mod fzcore;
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

/// 托盘二进制入口（Windows 走 Win32 外壳；其他平台走跨平台骨架）。
pub fn run_tray() {
    entry::run_tray();
}

/// 布局编辑器二进制入口（Windows 走 Rust 原生 Win32 编辑器）。
pub fn run_editor(args: &[String]) -> i32 {
    #[cfg(windows)]
    {
        editor::run(args)
    }
    #[cfg(not(windows))]
    {
        let _ = args;
        println!("rust-fancyzones-editor is only available on Windows");
        1
    }
}
