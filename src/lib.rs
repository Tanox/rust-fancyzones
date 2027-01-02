//! rust-fancyzones共享库：托盘外壳、设置面板、更新与本体（Rust 重构版）。
//!
//! 平台分层：`platform` 提供各平台基础能力，`backend` 定义窗口布局后端接口。
//! 配置读写、热键、布局解析与 CLI 跨平台共享；Windows 走 Win32 外壳 + rust-fancyzones 本体，
//! macOS 有原生 AppKit 托盘/面板与 Accessibility/Quartz 吸附后端（待真机验收），
//! Linux 目前只有共享核心、CLI 与窗口后端骨架。
//! 托盘、本体与布局编辑器合并为单一 `rust-fancyzones.exe`，由入口按 `role` 分发复用同一份模块。

mod backend;
mod entry;
mod platform;
#[cfg(windows)]
mod reentry;
mod role;

#[cfg(not(windows))]
mod cross_platform;
#[cfg(windows)]
mod draw_util;

// 跨平台共享核心
mod applied_io;
mod backup_export;
mod backup_format;
mod backup_restore;
mod cli;
mod cli_hotkey;
mod cli_layout;
mod cli_layout_hotkey;
mod fnv;
mod hotkey;
mod ids;
mod json_util;
mod keycode;
mod layout_assignments;
mod layout_hotkeys;
mod layout_parse;
mod layouts;
mod panic_hook;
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
mod atomic_hwnd;
#[cfg(windows)]
mod editor;
#[cfg(windows)]
#[path = "editor/editor_templates.rs"]
mod editor_templates;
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
mod monitor_model;
#[cfg(windows)]
mod monitors;
#[cfg(windows)]
mod shortcut;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod tray_warning;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod w32;
#[cfg(windows)]
mod w32_types;
#[cfg(windows)]
mod wm_app_ids;

/// 程序唯一入口：托盘（默认）/ 本体（`--core`）/ 布局编辑器（`--editor`）。
pub fn run_tray() {
    entry::run_tray();
}
