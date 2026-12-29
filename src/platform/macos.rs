//! macOS 平台骨架：控制台输出与配置目录。
//! 原生托盘/设置面板（Cocoa/AppKit）与窗口吸附后端（Accessibility/Quartz）在后续任务实现。

use std::path::PathBuf;

pub fn setup_console() {}

pub fn out(text: &str) {
    print!("{text}");
}

/// 配置目录：`RUST_FANCYZONES_CONFIG_DIR` 优先（测试隔离），否则 `~/Library/Application Support/FancyZones`。
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("RUST_FANCYZONES_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("FancyZones")
}
