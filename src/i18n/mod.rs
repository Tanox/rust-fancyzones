//! 托盘与设置面板多语言：简中（默认）→ 繁中 → 英文 → 日文，词条缺失回退简中。
//!
//! 语言由系统 UI 语言决定（`GetUserDefaultUILanguage`），可用 `FANCYZONES_LANG`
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
    /// 解析 Windows LANGID（低字节主语言，高字节子语言）。
    pub fn from_langid(id: u16) -> Self {
        let primary = id & 0xFF;
        let sub = id >> 8;
        match primary {
            0x04 => match sub {
                0x02 | 0x03 | 0x06 => Self::ZhTw, // 繁中：台湾 / 香港 / 澳门
                _ => Self::ZhCn,                  // 简中：大陆 / 新加坡 / 其他
            },
            0x09 => Self::En,
            0x11 => Self::Ja,
            _ => Self::ZhCn,
        }
    }

    /// 解析 `FANCYZONES_LANG` 之类的语言代码，未知返回 None。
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
        if let Ok(code) = std::env::var("FANCYZONES_LANG") {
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

fn lookup_with(
    lang: Lang,
    key: &str,
    pairs: &[(&'static str, &'static str)],
) -> &'static str {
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

/// 取当前语言的词条；缺失时回退简中，再缺失则原样返回 key。
pub fn lookup(lang: Lang, key: &str) -> &'static str {
    lookup_with(lang, key, lang.pairs())
}

pub fn t(key: &str) -> &'static str {
    lookup(lang(), key)
}

/// 取词条并替换 `{0}` / `{1}` / … 占位符。
pub fn tf(key: &str, args: &[&str]) -> String {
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
mod tests {
    use super::*;

    #[test]
    fn detects_langid_primary_and_sublanguage() {
        assert_eq!(Lang::from_langid(0x0804), Lang::ZhCn);
        assert_eq!(Lang::from_langid(0x1004), Lang::ZhCn); // zh-SG
        assert_eq!(Lang::from_langid(0x0404), Lang::ZhTw);
        assert_eq!(Lang::from_langid(0x0C04), Lang::ZhTw); // zh-HK
        assert_eq!(Lang::from_langid(0x0409), Lang::En);
        assert_eq!(Lang::from_langid(0x0411), Lang::Ja);
        assert_eq!(Lang::from_langid(0x0000), Lang::ZhCn);
    }

    #[test]
    fn parses_language_codes() {
        assert_eq!(Lang::from_code("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_code("zh_Hant"), Some(Lang::ZhTw));
        assert_eq!(Lang::from_code("en"), Some(Lang::En));
        assert_eq!(Lang::from_code(" ja-JP "), Some(Lang::Ja));
        assert_eq!(Lang::from_code("ko-KR"), None);
    }

    #[test]
    fn falls_back_to_simplified_chinese() {
        assert_eq!(
            lookup_with(Lang::En, "tray_menu_exit", &[]),
            lookup(Lang::ZhCn, "tray_menu_exit")
        );
        assert_eq!(lookup(Lang::ZhCn, "__not_a_key__"), "__not_a_key__");
    }

    #[test]
    fn formats_placeholders_safely() {
        assert_eq!(
            format_template("已套用「{0}」到 {1} #{2}（{3}）", &["主显示器", "HPN", "3"]),
            "已套用「主显示器」到 HPN #3（{3}）"
        );
        assert_eq!(format_template("50% {unknown}", &["x"]), "50% {unknown}");
        assert_eq!(format_template("no placeholder", &[]), "no placeholder");
    }

    #[test]
    fn all_languages_have_identical_complete_keys() {
        let expected = zh_cn::PAIRS;
        assert!(!expected.is_empty());
        for (lang, pairs) in [
            (Lang::ZhCn, zh_cn::PAIRS),
            (Lang::ZhTw, zh_tw::PAIRS),
            (Lang::En, en::PAIRS),
            (Lang::Ja, ja::PAIRS),
        ] {
            let keys: Vec<&str> = pairs.iter().map(|(k, _)| *k).collect();
            assert_eq!(keys.len(), expected.len(), "{lang:?} 词条数不一致");
            for (key, value) in pairs {
                assert!(!value.is_empty(), "{lang:?} 的 {key} 为空");
                assert!(
                    expected.iter().any(|(k, _)| k == key),
                    "{lang:?} 出现多余词条 {key}"
                );
            }
            assert_eq!(
                keys.iter().filter(|k| keys.iter().any(|o| o == k)).count(),
                keys.len(),
                "{lang:?} 存在重复键"
            );
        }
    }
}
