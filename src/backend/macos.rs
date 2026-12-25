//! macOS 窗口后端骨架：计划通过 Accessibility + Quartz 实现窗口吸附与布局。

use super::{DisplayInfo, LayoutSpec, WindowBackend};

pub struct MacBackend;

impl MacBackend {
    pub fn new() -> Self {
        Self
    }
}

impl WindowBackend for MacBackend {
    fn platform(&self) -> &'static str {
        "macos（窗口后端未实现）"
    }

    fn displays(&self) -> Result<Vec<DisplayInfo>, String> {
        Err("macOS 显示器枚举尚未实现".into())
    }

    fn apply_layout(&self, _display_id: &str, _layout: &LayoutSpec) -> Result<(), String> {
        Err("macOS 窗口布局后端尚未实现".into())
    }
}
