//! FancyZones 本体（Rust 重写）：Windows 专用，随 `FancyZonesCore.exe` 发布。
//! 子模块：设置模型、显示器/工作区、布局像素几何、拖拽吸附、覆盖层、
//! 键盘钩子、编辑器拉起、配置热加载与诊断命令行。

pub mod app;
pub mod applied;
pub mod commands;
pub mod diag;
pub mod drag;
pub mod editor;
pub mod keyboard;
pub mod monitor;
pub mod overlay;
pub mod rect;
pub mod settings;
pub mod state;
pub mod watch;
pub mod window;
pub mod zones;
