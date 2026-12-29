//! 命令行 `--layout-hotkey`：按布局 uuid 或名称设置/移除快速切换数字键（0–9）。
//!
//! 用法：`--layout-hotkey <布局名或uuid> <0-9|none>` 或 `--layout-hotkey=<布局名或uuid> <0-9|none>`。

use crate::layout_hotkeys;
use crate::layouts::{self, LayoutView};
use crate::platform::out;

fn usage() {
    out("用法：--layout-hotkey <布局名或uuid> <0-9|none>\n");
    out("示例：--layout-hotkey 我的布局 1    或   --layout-hotkey {GUID} none\n");
}

/// 解析数字键：`none`/`off` 表示移除，其余须为 0–9。
fn parse_key(raw: &str) -> Result<Option<i32>, ()> {
    let lower = raw.trim().to_ascii_lowercase();
    if lower == "none" || lower == "off" {
        return Ok(None);
    }
    match lower.parse::<i32>() {
        Ok(k) if (0..=9).contains(&k) => Ok(Some(k)),
        _ => Err(()),
    }
}

/// 先按 uuid 精确匹配，再按名称（不区分大小写）匹配。
fn resolve<'a>(views: &'a [LayoutView], target: &str) -> Option<&'a LayoutView> {
    views
        .iter()
        .find(|v| v.uuid.eq_ignore_ascii_case(target))
        .or_else(|| views.iter().find(|v| v.name.eq_ignore_ascii_case(target)))
}

/// 收集 `--layout-hotkey` 后的参数（遇到下一个 `--` 开关停止）。
fn collect_tokens(args: &[String], pos: usize) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    if let Some(rest) = args[pos].strip_prefix("--layout-hotkey=") {
        tokens.extend(rest.split_whitespace().map(str::to_string));
    }
    for arg in &args[pos + 1..] {
        if arg.starts_with("--") {
            break;
        }
        tokens.push(arg.clone());
    }
    tokens
}

pub fn run(args: &[String]) -> bool {
    let Some(pos) = args
        .iter()
        .position(|a| a == "--layout-hotkey" || a.starts_with("--layout-hotkey="))
    else {
        return false;
    };
    let tokens = collect_tokens(args, pos);
    if tokens.len() < 2 {
        usage();
        return true;
    }
    let target = tokens[0].trim();
    let key = match parse_key(&tokens[1]) {
        Ok(key) => key,
        Err(()) => {
            out("快速切换热键需为 0–9 或 none\n");
            return true;
        }
    };
    let views = layouts::list_views();
    let Some(view) = resolve(&views, target) else {
        out(&format!("找不到布局：{target}\n"));
        return true;
    };
    if let Some(k) = key {
        let taken = layout_hotkeys::map()
            .into_iter()
            .find(|(uuid, v)| *v == k && !uuid.eq_ignore_ascii_case(&view.uuid))
            .map(|(uuid, _)| uuid);
        if let Some(other) = taken {
            let name = views
                .iter()
                .find(|v| v.uuid.eq_ignore_ascii_case(&other))
                .map(|v| v.name.clone())
                .unwrap_or(other);
            out(&format!(
                "数字 {k} 已被布局「{name}」占用，请换一个或先移除\n"
            ));
            return true;
        }
    }
    match layout_hotkeys::set(&view.uuid, key) {
        Ok(()) => {
            if let Some(k) = key {
                out(&format!("{} 的快速切换热键已设为 {k}\n", view.name));
            } else {
                out(&format!("{} 已移除快速切换热键\n", view.name));
            }
        }
        Err(err) => out(&format!("保存失败：{err}\n")),
    }
    true
}

#[cfg(test)]
#[path = "cli_layout_hotkey_tests.rs"]
mod tests;
