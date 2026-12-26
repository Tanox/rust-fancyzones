//! FancyZones 独立版外壳（Rust 重构版）：托盘宿主 + 设置面板 + 命令行。
//! 模块实现位于共享库 `fancyzones_tray`，本文件仅保留二进制入口。

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    fancyzones_tray::run_tray();
}
