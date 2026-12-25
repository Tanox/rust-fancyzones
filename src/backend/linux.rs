//! Linux 窗口后端骨架：计划通过 X11 / Wayland 协议实现窗口吸附与布局。

use super::{DisplayInfo, LayoutSpec, WindowBackend};

pub struct LinuxBackend;

impl LinuxBackend {
    pub fn new() -> Self {
        Self
    }
}

impl WindowBackend for LinuxBackend {
    fn platform(&self) -> &'static str {
        "linux（窗口后端未实现）"
    }

    fn displays(&self) -> Result<Vec<DisplayInfo>, String> {
        Err("Linux 显示器枚举尚未实现".into())
    }

    fn apply_layout(&self, _display_id: &str, _layout: &LayoutSpec) -> Result<(), String> {
        Err("Linux 窗口布局后端尚未实现".into())
    }
}
