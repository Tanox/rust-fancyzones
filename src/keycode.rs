//! 命令行 `--sethotkey` 的按键标记解析（如 `win+shift+\``、`ctrl+alt+K`、`f5`）。

use crate::hotkey::Hotkey;

pub fn parse_key_token(token: &str) -> i32 {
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
        let valid = i32::from_str_radix(hex, 16)
            .ok()
            .filter(|n| (1..=0xFF).contains(n));
        return valid.unwrap_or(0);
    }

    token
        .parse::<i32>()
        .ok()
        .filter(|n| (1..=0xFF).contains(n))
        .unwrap_or(0)
}

/// 解析 `--sethotkey` 的完整组合键字符串：未知令牌、多个主键或越界 VK 一律拒绝。
pub fn parse_hotkey_spec(value: &str) -> Result<Hotkey, String> {
    let mut hotkey = Hotkey::default();
    let mut key_code = 0;
    for token in value
        .split('+')
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
    {
        match token.as_str() {
            "win" => hotkey.win = true,
            "ctrl" => hotkey.ctrl = true,
            "alt" => hotkey.alt = true,
            "shift" => hotkey.shift = true,
            other => {
                let code = parse_key_token(other);
                if code == 0 {
                    return Err(format!("无法识别按键: {other}"));
                }
                if key_code != 0 {
                    return Err("只能指定一个主键".into());
                }
                key_code = code;
            }
        }
    }
    if key_code == 0 {
        return Err("无法识别按键".into());
    }
    hotkey.code = key_code;
    Ok(hotkey)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_spec_validation() {
        let ok = parse_hotkey_spec("win+shift+`").unwrap();
        assert!(ok.win && ok.shift && ok.code == 0xC0);
        assert_eq!(parse_hotkey_spec("ctrl+alt+0x7B").unwrap().code, 0x7B);
        assert!(parse_hotkey_spec("win+shift+bogus").is_err());
        assert!(parse_hotkey_spec("win+shift+a+b").is_err());
        assert!(parse_hotkey_spec("win+shift+0x1FF").is_err());
        assert!(parse_hotkey_spec("win+shift+0x00").is_err());
        assert!(parse_hotkey_spec("win+shift").is_err());
    }
}
