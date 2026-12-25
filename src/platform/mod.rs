//! 平台抽象层：按目标平台导出 Win32 / macOS / Linux 实现。
//!
//! 各平台模块提供同名的基础能力（控制台输出、配置目录等）。Win32 专有
//! 功能（窗口、托盘、GDI、Shell）只存在于 `windows.rs`，其他平台各自用
//! 原生 API 实现，不共享 Win32 代码。

#[cfg(windows)]
mod win_process;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use win_process::exe_name_matches;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
