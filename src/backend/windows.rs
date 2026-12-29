//! Windows 后端适配骨架：显示器枚举复用现有 `monitors` 模块；
//! 布局写入仍由 Win32 面板 / `--apply-layout`（rust-fancyzones 本体链路）负责。

use super::{DisplayInfo, LayoutSpec, WindowBackend};

pub struct WindowsBackend;

impl WindowsBackend {
    pub fn new() -> Self {
        Self
    }
}

impl WindowBackend for WindowsBackend {
    fn platform(&self) -> &'static str {
        "windows"
    }

    fn displays(&self) -> Result<Vec<DisplayInfo>, String> {
        Ok(crate::monitors::monitors()
            .into_iter()
            .map(|m| DisplayInfo {
                id: m.instance.clone(),
                name: m.label(),
                x: 0,
                y: 0,
                width: m.width,
                height: m.height,
                primary: m.primary,
            })
            .collect())
    }

    fn apply_layout(&self, _display_id: &str, _layout: &LayoutSpec) -> Result<(), String> {
        Err("Windows 布局写入请走现有面板或 --apply-layout".into())
    }
}
