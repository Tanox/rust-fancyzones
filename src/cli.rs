//! 命令行模式：脚本化查看/修改设置、列出布局。

use crate::layouts;
use crate::platform::out;
use crate::store::{self, Store};

pub const GET_KEYS: [&str; 8] = [
    "fancyzones_shiftDrag",
    "fancyzones_overrideSnapHotkeys",
    "fancyzones_quickLayoutSwitch",
    "fancyzones_showZoneNumber",
    "fancyzones_highlight_opacity",
    "fancyzones_zoneHighlightColor",
    "fancyzones_editor_hotkey",
    "fancyzones_excluded_apps",
];

/// 返回 true 表示这条命令已经在 CLI 里处理完，不用进 GUI。
pub fn run(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if crate::update::cli::run(args) {
        return true;
    }
    let mut store = Store::load();
    if let Some(err) = store.load_error() {
        out(&format!("配置读取异常：{err}\n"));
    }

    if has("--get") {
        out(&format!("配置文件: {}\n", store::settings_file().display()));
        for id in GET_KEYS {
            let value = if id.ends_with("hotkey") {
                store.describe_hotkey(id)
            } else if id.ends_with("opacity") {
                store.get_int(id, 0).to_string()
            } else if id.ends_with("Color") {
                store.get_string(id, "")
            } else if id.ends_with("excluded_apps") {
                store.get_string(id, "").replace('\r', "|")
            } else {
                bool_text(store.get_bool(id, bool_default(id))).to_string()
            };
            out(&format!("  {id} = {value}\n"));
        }
        return true;
    }

    let mut sets: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--set" && i + 1 < args.len() && args[i + 1].contains('=') {
            i += 1;
            sets.push(args[i].clone());
        } else if let Some(rest) = arg.strip_prefix("--set=") {
            sets.push(rest.to_string());
        }
        i += 1;
    }

    if !sets.is_empty() {
        for body in &sets {
            let Some(idx) = body.find('=') else {
                out(&format!("忽略无效参数: {body}\n"));
                continue;
            };
            if idx == 0 {
                out(&format!("忽略无效参数: {body}\n"));
                continue;
            }
            let key = body[..idx].trim().to_string();
            let raw = body[idx + 1..].trim().to_string();
            if let Err(msg) = crate::settings_keys::validate_set_key(&key) {
                out(&format!("{msg}\n"));
                continue;
            }
            if let Err(msg) = crate::settings_keys::validate_set_value(&key, &raw) {
                out(&format!("{msg}\n"));
                continue;
            }

            if key.ends_with("Color") {
                store.set_string(&key, &raw);
            } else if let Some(flag) = parse_bool(&raw) {
                store.set_bool(&key, flag);
            } else if let Ok(number) = raw.parse::<i32>() {
                store.set_int(&key, number);
            } else {
                store.set_string(&key, &raw);
            }
            out(&format!("  {key} := {raw}\n"));
        }

        match store.save() {
            Ok(()) => out("已保存，rust-fancyzones 会自动重载。\n"),
            Err(err) => out(&format!("保存失败：{err}\n")),
        }
        return true;
    }

    if crate::cli_hotkey::run(args) {
        return true;
    }

    if crate::cli_layout_hotkey::run(args) {
        return true;
    }

    if has("--layouts") {
        let layouts = layouts::list_views();
        if layouts.is_empty() {
            out("还没有自定义布局\n");
        }
        for layout in &layouts {
            out(&format!(
                "  {:<24} {:<22} 用于: {}\n",
                layout.name, layout.geometry, layout.applied_to
            ));
        }
        return true;
    }

    if crate::cli_layout::run(args) {
        return true;
    }

    if has("--path") {
        out(&format!("{}\n", store::settings_file().display()));
        return true;
    }

    false
}

/// `--get` 里布尔开关取不到键时的默认值，必须与设置面板 `ui::toggle::keys::toggle_default`
/// 一致（两处显示同一个值；Windows 下有单测核对）。
pub(crate) fn bool_default(id: &str) -> bool {
    matches!(
        id,
        "fancyzones_shiftDrag" | "fancyzones_quickLayoutSwitch" | "fancyzones_showZoneNumber"
    )
}

fn bool_text(value: bool) -> &'static str {
    if value {
        "True"
    } else {
        "False"
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}
