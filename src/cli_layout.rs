//! 布局切换相关命令行：`--monitors` / `--apply-layout` / `--restore-applied`。

use crate::applied;
use crate::layouts;
use crate::platform::out;

pub fn run(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--monitors") {
        let monitors = layouts::current_monitors();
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
        match layouts::apply_from_cli(&tokens[0], &tokens[1]) {
            Ok(message) => out(&format!("{message}\n")),
            Err(err) => out(&format!("应用失败：{err}\n")),
        }
        return true;
    }

    if has("--restore-applied") {
        match applied::restore_backup() {
            Ok(message) => out(&format!("{message}\n")),
            Err(err) => out(&format!("恢复失败：{err}\n")),
        }
        return true;
    }

    false
}
