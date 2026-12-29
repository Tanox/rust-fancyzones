//! Linux 平台骨架：控制台输出与配置目录。
//! 原生托盘/设置面板与窗口吸附后端（X11/Wayland）在后续任务实现。

use std::path::PathBuf;

pub fn setup_console() {}

pub fn out(text: &str) {
    print!("{text}");
}

/// 配置目录：`RUST_FANCYZONES_CONFIG_DIR` 优先（测试隔离），否则 `$XDG_CONFIG_HOME/fancyzones`
/// 或 `~/.config/fancyzones`。
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("RUST_FANCYZONES_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("fancyzones");
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".config").join("fancyzones")
}
