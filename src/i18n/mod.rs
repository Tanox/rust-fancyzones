//! 托盘与设置面板多语言：简中（默认）→ 繁中 → 英文 → 日文，词条缺失回退简中。
//!
//! 语言由系统 UI 语言决定（`GetUserDefaultUILanguage`），可用 `RUST_FANCYZONES_LANG`
//! 覆盖以便验收；进程启动时确定一次，切换系统语言后重启托盘生效。

use std::sync::OnceLock;
use windows::Win32::Globalization::GetUserDefaultUILanguage;

mod en;
mod ja;
mod zh_cn;
mod zh_tw;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    ZhCn,
    ZhTw,
    En,
    Ja,
}

impl Lang {
    /// 解析 Windows LANGID（低 10 位主语言，高 6 位子语言，即 `MAKELANGID` 布局）。
    pub fn from_langid(id: u16) -> Self {
        let primary = id & 0x3FF;
        let sub = id >> 10;
        match primary {
            0x04 => match sub {
                0x01 | 0x03 | 0x05 => Self::ZhTw, // 繁中：台湾 / 香港 / 澳门
                _ => Self::ZhCn,                  // 简中：大陆 / 新加坡 / 其他
            },
            0x09 => Self::En,
            0x11 => Self::Ja,
            _ => Self::ZhCn,
        }
    }

    /// 解析 `RUST_FANCYZONES_LANG` 之类的语言代码，未知返回 None。
    pub fn from_code(code: &str) -> Option<Self> {
        let c = code.trim().to_ascii_lowercase().replace('_', "-");
        match c.as_str() {
            "zh" | "zh-cn" | "zh-hans" | "zh-sg" => Some(Self::ZhCn),
            "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" => Some(Self::ZhTw),
            "en" | "en-us" | "en-gb" => Some(Self::En),
            "ja" | "ja-jp" => Some(Self::Ja),
            _ => None,
        }
    }

    pub fn detect() -> Self {
        if let Ok(code) = std::env::var("RUST_FANCYZONES_LANG") {
            if let Some(lang) = Self::from_code(&code) {
                return lang;
            }
        }
        Self::from_langid(unsafe { GetUserDefaultUILanguage() })
    }

    fn pairs(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::ZhCn => zh_cn::PAIRS,
            Self::ZhTw => zh_tw::PAIRS,
            Self::En => en::PAIRS,
            Self::Ja => ja::PAIRS,
        }
    }
}

static LANG: OnceLock<Lang> = OnceLock::new();

pub fn lang() -> Lang {
    *LANG.get_or_init(Lang::detect)
}

fn lookup_in(key: &'static str, pairs: &[(&'static str, &'static str)]) -> &'static str {
    pairs
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .or_else(|| {
            zh_cn::PAIRS
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| *v)
        })
        .unwrap_or(key)
}

/// 取指定语言的词条；缺失时回退简中，再缺失则原样返回 key。
pub fn lookup(lang: Lang, key: &'static str) -> &'static str {
    lookup_in(key, lang.pairs())
}

pub fn t(key: &'static str) -> &'static str {
    lookup(lang(), key)
}

/// 取词条并替换 `{0}` / `{1}` / … 占位符。
pub fn tf(key: &'static str, args: &[&str]) -> String {
    format_template(t(key), args)
}

pub fn format_template(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(pos) = rest.find('{') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        let Some(end) = after.find('}') else {
            out.push('{');
            rest = after;
            continue;
        };
        let token = &after[..end];
        if let Ok(index) = token.parse::<usize>() {
            if let Some(arg) = args.get(index) {
                out.push_str(arg);
            } else {
                out.push('{');
                out.push_str(token);
                out.push('}');
            }
        } else {
            out.push('{');
            out.push_str(token);
            out.push('}');
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests;
