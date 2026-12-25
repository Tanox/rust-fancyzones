//! macOS 原生实现（仅 `target_os = "macos"` 编译）：
//! - `ffi`：Objective-C 运行时 / CoreFoundation / CoreGraphics / ApplicationServices 的外部声明
//! - `objc` / `msg`：Objective-C 字符串/类小工具与 `objc_msgSend` 强类型包装
//! - `app` / `window` / `panel` / `controls` / `state`：AppKit 菜单栏托盘（NSStatusItem）、
//!   设置面板构建与读写逻辑
//! - `ax`：Accessibility 窗口位置/大小读写与坐标命中
//! - `displays`：CoreGraphics 显示器枚举
//! - `snap`：全局鼠标松开事件 → 按显示器布局绑定把窗口吸附到分区

pub mod app;
pub mod ax;
pub mod controls;
pub mod displays;
pub mod ffi;
pub mod msg;
pub mod objc;
pub mod panel;
pub mod snap;
pub mod state;
pub mod window;
