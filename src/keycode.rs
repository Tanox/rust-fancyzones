//! 命令行 `--sethotkey` 的按键标记解析（如 `win+shift+\``、`ctrl+alt+K`、`f5`）。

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
        if let Ok(n) = i32::from_str_radix(hex, 16) {
            return n;
        }
    }

    token.parse::<i32>().unwrap_or(0)
}
