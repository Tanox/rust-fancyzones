//! 显示器与 DPI 的中性模型：只放数据与纯换算，不含枚举、窗口或任何副作用。
//!
//! 本体（`fzcore\`）与外壳（设置面板、卡片编辑器、命令行）都依赖本模块，避免
//! 「本体反过来依赖外壳 UI 模块」。原位置保留 `pub use` 桥，老路径继续可用：
//! `crate::monitors::Monitor`、`crate::fzcore::monitor::MonitorGeom`、
//! `crate::draw_util::{dpi_scale, scaled}`。

use windows::Win32::Foundation::RECT;

/// 单个显示器的身份与分辨率，`monitor`/`instance` 由 `device.monitor-instance` 规则拆出。
#[derive(Clone, Debug)]
pub struct Monitor {
    pub monitor: String,
    pub instance: String,
    pub number: i32,
    pub serial: String,
    pub virtual_desktop: String,
    pub device_name: String,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

impl Monitor {
    /// 界面与命令行展示用：`XMI27A1 #1 3840×2160`。
    pub fn label(&self) -> String {
        let mut text = format!(
            "{} #{}  {}×{}",
            self.monitor, self.number, self.width, self.height
        );
        if self.primary {
            text.push_str("（主）");
        }
        text
    }

    pub fn identity(&self) -> String {
        if self.instance.is_empty() {
            self.monitor.clone()
        } else {
            format!("{}#{}", self.monitor, self.instance)
        }
    }
}

/// 本体用的显示器几何信息：`HMONITOR`、身份、显示器矩形、工作区（`rcWork`）与 DPI。
#[derive(Clone, Debug)]
pub struct MonitorGeom {
    pub handle: isize,
    pub monitor: Monitor,
    pub work: RECT,
    pub dpi: u32,
}

/// 逻辑 DPI 与 96 DPI 基准的换算比例。
pub(crate) fn dpi_scale(dpi: u32) -> f32 {
    dpi as f32 / 96.0
}

/// 按 DPI 缩放逻辑像素并四舍五入。
pub(crate) fn scaled(dpi: u32, value: i32) -> i32 {
    (value as f32 * dpi_scale(dpi)).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_scale_uses_96_baseline() {
        assert_eq!(dpi_scale(96), 1.0);
        assert_eq!(scaled(96, 20), 20);
        assert_eq!(scaled(192, 20), 40);
    }

    #[test]
    fn identity_prefers_instance() {
        let mut m = Monitor {
            monitor: "XMI27A1".into(),
            instance: "4&1a2b".into(),
            number: 1,
            serial: String::new(),
            virtual_desktop: String::new(),
            device_name: r"\\.\DISPLAY1".into(),
            width: 3840,
            height: 2160,
            primary: true,
        };
        assert_eq!(m.identity(), "XMI27A1#4&1a2b");
        assert_eq!(m.label(), "XMI27A1 #1  3840×2160（主）");
        m.instance.clear();
        assert_eq!(m.identity(), "XMI27A1");
    }
}
