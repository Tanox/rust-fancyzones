//! macOS / Linux 入口骨架：平台专用 UI 与窗口后端尚未实现，
//! 当前只提供版本、帮助、显示器自检与配置目录提示。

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
            "用法：fancyzones-tray [--version] [--help] [--monitors]\n\
             当前平台仅完成平台分层骨架，原生界面与窗口布局后端尚未实现。\n",
        );
        return;
    }

    if has("--monitors") {
        let backend = backend::platform_backend();
        match backend.displays() {
            Ok(list) if list.is_empty() => platform::out("没有检测到显示器\n"),
            Ok(list) => {
                for (index, display) in list.iter().enumerate() {
                    platform::out(&format!(
                        "  {}. {}  {}×{}  id={}\n",
                        index + 1,
                        display.name,
                        display.width,
                        display.height,
                        display.id
                    ));
                }
            }
            Err(err) => platform::out(&format!("{err}\n")),
        }
        return;
    }

    platform::out(&format!(
        "FancyZones 外壳 {}（{}）\n",
        env!("CARGO_PKG_VERSION"),
        backend::platform_backend().platform()
    ));
    platform::out("当前仅完成平台分层骨架：原生界面与窗口布局后端尚未实现。\n");
    platform::out(&format!("配置目录: {}\n", platform::config_dir().display()));
}
