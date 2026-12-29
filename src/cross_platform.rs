//! macOS / Linux 入口：共享核心（配置读写、布局解析、布局绑定、CLI）跨平台可用。
//! macOS 无参数或 `--settings` 启动 AppKit 原生托盘/面板与 Accessibility/Quartz 吸附后端；
//! Linux 仍为占位（共享 CLI 可用，原生界面与窗口后端待在 T-11 实现）。

#[cfg(not(target_os = "macos"))]
use crate::backend::{self, WindowBackend};
use crate::platform;

pub fn run(args: &[String]) {
    platform::setup_console();
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--version") {
        platform::out(&format!("rust-fancyzones {}\n", env!("CARGO_PKG_VERSION")));
        return;
    }

    if has("--help") || has("-h") {
        #[cfg(target_os = "macos")]
        let note = "无参数启动 macOS 原生托盘（菜单栏 FZ 图标），--settings 直接打开设置面板；\n\
                    配置读写、布局列表、显示器枚举与布局套用（--monitors/--apply-layout）均可用。\n";
        #[cfg(not(target_os = "macos"))]
        let note = "配置读写与布局列表已跨平台共享；原生界面与窗口吸附后端在当前平台尚未实现。\n";
        platform::out(&format!(
            "用法：rust-fancyzones [--version] [--help] [--settings] [--get] [--set key=value]\n\
             \x20                    [--sethotkey combo] [--layouts] [--path] [--monitors]\n\
             \x20                    [--apply-layout 布局 显示器] [--restore-applied]\n\
             \x20                    [--check-update] [--update]\n{note}"
        ));
        return;
    }

    if args.iter().any(|a| a.starts_with("--")) && crate::cli::run(args) {
        return;
    }

    #[cfg(target_os = "macos")]
    {
        crate::macos::app::run(has("--settings"));
    }

    #[cfg(not(target_os = "macos"))]
    {
        platform::out(&format!(
            "rust-fancyzones 外壳 {}（{}）\n",
            env!("CARGO_PKG_VERSION"),
            backend::platform_backend().platform()
        ));
        platform::out(
            "配置读写与布局列表已可用（--get/--set/--sethotkey/--layouts/--path/--restore-applied）；\n\
             原生托盘/设置面板与窗口吸附后端尚未实现。\n",
        );
        platform::out(&format!("配置目录: {}\n", platform::config_dir().display()));
    }
}
