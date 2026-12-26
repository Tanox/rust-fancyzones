//! 命令行模式：脚本化查看/修改设置、列出布局。

use crate::hotkey::Hotkey;
use crate::keycode::parse_key_token;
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

        #[cfg(windows)]
        if let Err(conflict) = check_editor_hotkey(&store, &hotkey) {
            out(&format!("{conflict}\n"));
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

/// 保存前校验编辑器热键：与当前配置相同放行，否则试注册探测占用。
#[cfg(windows)]
fn check_editor_hotkey(store: &Store, next: &Hotkey) -> Result<(), String> {
    let current = store.get_hotkey("fancyzones_editor_hotkey");
    crate::hotkey_probe::check_change(&current, next)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
    };

    const PROBE_HOLD_ID: i32 = 0x7A33;

    fn store_with_current(code: i32) -> Store {
        let text = format!(
            r#"{{"properties":{{"fancyzones_editor_hotkey":{{"value":{{"win":true,"ctrl":false,"alt":false,"shift":true,"code":{code},"key":""}}}}}}}}"#
        );
        Store::from_text(&text).unwrap()
    }

    fn candidate(code: i32) -> Hotkey {
        Hotkey {
            win: false,
            ctrl: true,
            alt: true,
            shift: true,
            code,
        }
    }

    #[test]
    fn same_as_current_passes() {
        let store = store_with_current(0xC0);
        let current = store.get_hotkey("fancyzones_editor_hotkey");
        // 与当前配置相同：即使本体正持有该键也放行
        assert!(check_editor_hotkey(&store, &current).is_ok());
    }

    #[test]
    fn occupied_combo_is_rejected() {
        let cand = candidate(0x78);
        let mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0);
        let held = unsafe { RegisterHotKey(None, PROBE_HOLD_ID, mods, cand.code as u32).is_ok() };
        if !held {
            // 无交互桌面等环境无法注册热键，跳过占用态断言
            return;
        }
        let store = store_with_current(0xC0);
        let err = check_editor_hotkey(&store, &cand).unwrap_err();
        assert!(err.contains("F9"));
        assert!(!err.contains('{'));
        unsafe {
            let _ = UnregisterHotKey(None, PROBE_HOLD_ID);
        }
    }
}
