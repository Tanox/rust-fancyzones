//! 命令行模式：脚本化查看/修改设置、列出布局。

use crate::platform::out;
use crate::store::{self, Hotkey, Store};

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
    let mut store = Store::load();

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
                bool_text(store.get_bool(id, false)).to_string()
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
            Ok(()) => out("已保存，FancyZones 会自动重载。\n"),
            Err(err) => out(&format!("保存失败：{err}\n")),
        }
        return true;
    }

    if let Some(arg) = args.iter().position(|a| a.starts_with("--sethotkey")) {
        let arg_text = &args[arg];
        let value = if let Some(idx) = arg_text.find('=') {
            arg_text[idx + 1..].to_string()
        } else {
            args.get(arg + 1).cloned().unwrap_or_default()
        };

        if value.trim().is_empty() {
            out("用法：--sethotkey win+shift+192  或  --sethotkey=ctrl+alt+K\n");
            return true;
        }

        let mut hotkey = Hotkey::default();
        for token in value.split('+').filter(|t| !t.is_empty()) {
            match token.trim().to_ascii_lowercase().as_str() {
                "win" => hotkey.win = true,
                "ctrl" => hotkey.ctrl = true,
                "alt" => hotkey.alt = true,
                "shift" => hotkey.shift = true,
                other => hotkey.code = parse_key_token(other),
            }
        }

        if hotkey.code == 0 {
            out("无法识别按键，示例：--sethotkey win+shift+`\n");
            return true;
        }

        store.set_hotkey("fancyzones_editor_hotkey", &hotkey);
        match store.save() {
            Ok(()) => out(&format!(
                "编辑器热键已设为 {}\n",
                store.describe_hotkey("fancyzones_editor_hotkey")
            )),
            Err(err) => out(&format!("保存失败：{err}\n")),
        }
        return true;
    }

    if has("--layouts") {
        let layouts = store::read_layouts();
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

    if has("--path") {
        out(&format!("{}\n", store::settings_file().display()));
        return true;
    }

    false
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

fn parse_key_token(token: &str) -> i32 {
    match token {
        "`" | "oem_3" | "~" => return 0xC0,
        "pageup" | "pgup" => return 0x21,
        "pagedown" | "pgdn" => return 0x22,
        "home" => return 0x24,
        "end" => return 0x23,
        "insert" | "ins" => return 0x2D,
        "delete" | "del" => return 0x2E,
        "left" => return 0x25,
        "up" => return 0x26,
        "right" => return 0x27,
        "down" => return 0x28,
        "space" => return 0x20,
        _ => {}
    }

    let chars: Vec<char> = token.chars().collect();
    if chars.len() == 1 {
        if chars[0].is_ascii_alphabetic() {
            return chars[0].to_ascii_uppercase() as i32;
        }
        if chars[0].is_ascii_digit() {
            return chars[0] as i32;
        }
    }

    if let Some(rest) = token.strip_prefix('f') {
        if let Ok(n) = rest.parse::<i32>() {
            if (1..=24).contains(&n) {
                return 0x6F + n;
            }
        }
    }

    if let Some(hex) = token
        .strip_prefix("0x")
        .or_else(|| token.strip_prefix("0X"))
    {
        if let Ok(n) = i32::from_str_radix(hex, 16) {
            return n;
        }
    }

    token.parse::<i32>().unwrap_or(0)
}
