//! 跨平台窗口布局后端抽象（骨架）。
//!
//! Windows 继续由现有 rust-fancyzones 本体 + Win32 外壳承载；macOS 计划接
//! Accessibility/Quartz，Linux 计划接 X11/Wayland。本模块只固定接口与
//! 模块边界，具体平台实现分任务推进。

#![allow(dead_code)]

/// 与平台无关的显示器描述。
#[derive(Clone, Debug)]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

/// 归一化分区矩形（0.0–1.0，相对工作区）。
#[derive(Clone, Debug)]
pub struct ZoneRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// 要应用到某块显示器的布局。后续接入共享的 `layout_parse` 输出。
#[derive(Clone, Debug)]
pub struct LayoutSpec {
    pub uuid: String,
    pub name: String,
    pub zones: Vec<ZoneRect>,
}

/// 各平台窗口后端需要实现的统一能力。
pub trait WindowBackend {
    fn platform(&self) -> &'static str;
    fn displays(&self) -> Result<Vec<DisplayInfo>, String>;
    fn apply_layout(&self, display_id: &str, layout: &LayoutSpec) -> Result<(), String>;
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::WindowsBackend as PlatformBackend;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::MacBackend as PlatformBackend;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::LinuxBackend as PlatformBackend;

/// 当前平台后端实例（骨架阶段只提供接口自检）。
pub fn platform_backend() -> PlatformBackend {
    PlatformBackend::new()
}
