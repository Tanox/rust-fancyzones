//! macOS / Linux 入口：共享核心（配置读写、热键、布局解析、CLI）已可用；
//! 原生托盘/面板与完整窗口布局/吸附后端尚未实现，窗口后端命令暂由骨架占位。

use crate::backend::{self, WindowBackend};
use crate::platform;

pub fn run(args: &[String]) {
    platform::setup_console();
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--version") {
        platform::out(&format!("fancyzones-tray {}\n", env!("CARGO_PKG_VERSION")));
        return;
    }

    if has("--help") || has("-h") {
        platform::out(
            "用法：fancyzones-tray [--version] [--help] [--get] [--set key=value] [--sethotkey combo]\n\
             \x20                    [--layouts] [--path] [--monitors] [--apply-layout 布局 显示器]\n\
             \x20                    [--restore-applied]\n\
             配置读写与布局列表已跨平台共享；原生界面与窗口吸附后端在当前平台尚未实现。\n",
        );
        return;
    }

    if args.iter().any(|a| a.starts_with("--")) && crate::cli::run(args) {
        return;
    }

    platform::out(&format!(
        "FancyZones 外壳 {}（{}）\n",
        env!("CARGO_PKG_VERSION"),
        backend::platform_backend().platform()
    ));
    platform::out("配置读写与布局列表已可用（--get/--set/--sethotkey/--layouts/--path/--restore-applied）；\n原生托盘/设置面板与窗口吸附后端尚未实现。\n");
    platform::out(&format!("配置目录: {}\n", platform::config_dir().display()));
}
