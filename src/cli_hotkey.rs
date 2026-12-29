//! 命令行 `--sethotkey`：设置编辑器 / 标签页切换 / 旋转模式热键（带冲突预检）。
//!
//! 用法：`--sethotkey [热键名] <组合>` 或 `--sethotkey=[热键名=]<组合>`；
//! 省略热键名时默认写编辑器热键（兼容旧用法）。

use crate::keycode::parse_hotkey_spec;
use crate::platform::out;
use crate::store::Store;

#[cfg(windows)]
use crate::hotkey::Hotkey;

/// 参数别名（小写）→ `settings.json` 键名。
const ALIASES: [(&str, &str); 9] = [
    ("editor", "fancyzones_editor_hotkey"),
    ("fancyzones_editor_hotkey", "fancyzones_editor_hotkey"),
    ("nexttab", "fancyzones_nextTab_hotkey"),
    ("fancyzones_nexttab_hotkey", "fancyzones_nextTab_hotkey"),
    ("prevtab", "fancyzones_prevTab_hotkey"),
    ("fancyzones_prevtab_hotkey", "fancyzones_prevTab_hotkey"),
    ("rotation", "fancyzones_monitorRotation_hotkey"),
    ("monitorrotation", "fancyzones_monitorRotation_hotkey"),
    (
        "fancyzones_monitorrotation_hotkey",
        "fancyzones_monitorRotation_hotkey",
    ),
];

fn resolve_key(name: &str) -> Option<&'static str> {
    let lower = name.trim().to_ascii_lowercase();
    ALIASES
        .iter()
        .find(|(alias, _)| *alias == lower)
        .map(|(_, key)| *key)
}

fn usage() {
    out("用法：--sethotkey [editor|nextTab|prevTab|monitorRotation] <组合>\n");
    out("示例：--sethotkey win+shift+`   或   --sethotkey nextTab win+ctrl+k\n");
}

/// 解析 `--sethotkey` 后面的参数，返回 `(设置键, 组合串)`。
fn parse_tokens(tokens: &[String]) -> Option<(String, String)> {
    let (key, combo) = match tokens {
        [single] => {
            let (head, tail) = match single.find('=') {
                Some(idx) => (&single[..idx], &single[idx + 1..]),
                None => ("", single.as_str()),
            };
            match resolve_key(head) {
                Some(key) => (key.to_string(), tail.to_string()),
                None => ("fancyzones_editor_hotkey".to_string(), single.clone()),
            }
        }
        [name, combo] => (resolve_key(name)?.to_string(), combo.clone()),
        _ => return None,
    };
    Some((key, combo.trim().to_string()))
}

pub fn run(args: &[String]) -> bool {
    let Some(pos) = args
        .iter()
        .position(|a| a == "--sethotkey" || a.starts_with("--sethotkey="))
    else {
        return false;
    };
    let flag = &args[pos];
    let mut tokens: Vec<String> = Vec::new();
    if let Some(rest) = flag.strip_prefix("--sethotkey=") {
        tokens.extend(rest.split_whitespace().map(str::to_string));
    } else {
        for arg in args.iter().skip(pos + 1).take(2) {
            if arg.starts_with("--") {
                break;
            }
            tokens.extend(arg.split_whitespace().map(str::to_string));
        }
    }
    if tokens.len() > 2 {
        usage();
        return true;
    }
    let Some((key, combo)) = parse_tokens(&tokens) else {
        usage();
        return true;
    };
    if combo.is_empty() {
        usage();
        return true;
    }
    let hotkey = match parse_hotkey_spec(&combo) {
        Ok(hotkey) => hotkey,
        Err(err) => {
            out(&format!("{err}，示例：--sethotkey win+shift+`\n"));
            return true;
        }
    };
    let mut store = Store::load();
    #[cfg(windows)]
    if let Err(conflict) = check_hotkey(&store, &key, &hotkey) {
        out(&format!("{conflict}\n"));
        return true;
    }
    store.set_hotkey(&key, &hotkey);
    match store.save() {
        Ok(()) => out(&format!("{key} 已设为 {}\n", store.describe_hotkey(&key))),
        Err(err) => out(&format!("保存失败：{err}\n")),
    }
    true
}

/// 保存前校验热键：与当前配置相同放行，否则试注册探测占用，并拒绝与其它热键重复。
#[cfg(windows)]
fn check_hotkey(store: &Store, key: &str, next: &Hotkey) -> Result<(), String> {
    let current = store.get_hotkey(key);
    crate::hotkey_probe::check_change(&current, next)?;
    for other in crate::settings_keys::HOTKEY_KEYS {
        if other == key {
            continue;
        }
        let held = store.get_hotkey(other);
        if next.code != 0 && held == *next {
            return Err(format!(
                "热键 {} 已被 {} 占用，请换一个组合键",
                next.describe(),
                other
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
