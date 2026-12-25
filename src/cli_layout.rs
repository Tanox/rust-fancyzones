//! 布局切换相关命令行：`--monitors` / `--apply-layout` / `--restore-applied`。
//! 配置恢复跨平台共享；显示器枚举与布局套用的 Windows 实现走 `layout_apply`，
//! macOS 走 `backend::macos`（Quartz 显示器 + `macos-layouts.json` 绑定），Linux 仍为占位。

use crate::applied_io;
#[cfg(windows)]
use crate::layout_apply;
use crate::platform::out;

pub fn run(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--monitors") {
        #[cfg(windows)]
        {
            let monitors = layout_apply::current_monitors();
            if monitors.is_empty() {
                out("没有检测到显示器\n");
            }
            for (index, monitor) in monitors.iter().enumerate() {
                out(&format!(
                    "  {}. {}  实例={} 序列号={}\n",
                    index + 1,
                    monitor.label(),
                    monitor.identity(),
                    monitor.serial
                ));
            }
        }
        #[cfg(not(windows))]
        {
            use crate::backend::{self, WindowBackend};
            match backend::platform_backend().displays() {
                Ok(list) if list.is_empty() => out("没有检测到显示器\n"),
                Ok(list) => {
                    for (index, display) in list.iter().enumerate() {
                        out(&format!(
                            "  {}. {}  {}×{}  id={}\n",
                            index + 1,
                            display.name,
                            display.width,
                            display.height,
                            display.id
                        ));
                    }
                }
                Err(err) => out(&format!("{err}\n")),
            }
        }
        return true;
    }

    if let Some(pos) = args
        .iter()
        .position(|a| a == "--apply-layout" || a.starts_with("--apply-layout="))
    {
        let mut tokens: Vec<String> = Vec::new();
        if let Some(rest) = args[pos].strip_prefix("--apply-layout=") {
            if !rest.trim().is_empty() {
                tokens.push(rest.trim().to_string());
            }
        }
        for arg in &args[pos + 1..] {
            if arg.starts_with("--") {
                break;
            }
            tokens.push(arg.clone());
        }
        if tokens.len() < 2 {
            out("用法：--apply-layout <布局名或uuid> <显示器序号或实例>\n");
            return true;
        }
        #[cfg(windows)]
        match layout_apply::apply_from_cli(&tokens[0], &tokens[1]) {
            Ok(message) => out(&format!("{message}\n")),
            Err(err) => out(&format!("应用失败：{err}\n")),
        }
        #[cfg(target_os = "macos")]
        match crate::backend::platform_backend().apply_selection(&tokens[0], &tokens[1]) {
            Ok(message) => out(&format!("{message}\n")),
            Err(err) => out(&format!("应用失败：{err}\n")),
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = (&tokens[0], &tokens[1]);
            out("当前平台尚未实现布局应用：Linux 窗口后端待接入（--layouts 仍可用）\n");
        }
        return true;
    }

    if has("--restore-applied") {
        match applied_io::restore_backup() {
            Ok(message) => out(&format!("{message}\n")),
            Err(err) => out(&format!("恢复失败：{err}\n")),
        }
        return true;
    }

    false
}
