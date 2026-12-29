//! rust-fancyzones外壳（Rust 重构版）：托盘宿主 + 设置面板 + 命令行。
//! 模块实现位于共享库 `rust_fancyzones`，本文件仅保留二进制入口。

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    rust_fancyzones::run_tray();
}
