//! 语言枚举：10 种语言、代码/自名常量表、LANGID 与 BCP-47 代码解析。

/// 界面支持的 10 种语言；顺序即托盘与下拉的展示顺序。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    ZhCn,
    ZhTw,
    En,
    Ja,
    Ko,
    De,
    Fr,
    Es,
    Ru,
    Pt,
}

impl Lang {
    /// 单一数据源：所有遍历都走它，新增语言只需改这里与各词条分片。
    pub const ALL: [Lang; 10] = [
        Self::ZhCn,
        Self::ZhTw,
        Self::En,
        Self::Ja,
        Self::Ko,
        Self::De,
        Self::Fr,
        Self::Es,
        Self::Ru,
        Self::Pt,
    ];

    /// BCP-47 语言代码（`language.json` 与 `RUST_FANCYZONES_LANG` 使用）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::En => "en",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Ru => "ru",
            Self::Pt => "pt",
        }
    }

    /// 本族语自名，界面语言项唯一显示文案；不放进词条表，避免被当前语言翻译。
    pub const fn autonym(self) -> &'static str {
        match self {
            Self::ZhCn => "简体中文",
            Self::ZhTw => "繁體中文",
            Self::En => "English",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Ru => "Русский",
            Self::Pt => "Português",
        }
    }

    /// 与 `ALL` 下标一致的紧凑编号（运行时原子状态用）。
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::ZhCn => 0,
            Self::ZhTw => 1,
            Self::En => 2,
            Self::Ja => 3,
            Self::Ko => 4,
            Self::De => 5,
            Self::Fr => 6,
            Self::Es => 7,
            Self::Ru => 8,
            Self::Pt => 9,
        }
    }

    /// 越界编号回退简中（只做兜底，不影响正确性）。
    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::ZhCn,
            1 => Self::ZhTw,
            2 => Self::En,
            3 => Self::Ja,
            4 => Self::Ko,
            5 => Self::De,
            6 => Self::Fr,
            7 => Self::Es,
            8 => Self::Ru,
            9 => Self::Pt,
            _ => Self::ZhCn,
        }
    }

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
            0x12 => Self::Ko,
            0x07 => Self::De,
            0x0C => Self::Fr,
            0x0A => Self::Es,
            0x19 => Self::Ru,
            0x16 => Self::Pt, // pt-BR(0x0416) 与 pt-PT(0x0816) 共用葡语表
            _ => Self::ZhCn,
        }
    }

    /// 解析语言代码（区域码归一到基语言，`zh` 额外按繁简子标签判定）；未知返回 `None`。
    pub fn from_code(code: &str) -> Option<Self> {
        let c = code.trim().to_ascii_lowercase().replace('_', "-");
        let base = c.split('-').next().unwrap_or("");
        match base {
            "zh" => {
                let traditional =
                    matches!(c.as_str(), "zh-tw" | "zh-hk" | "zh-mo") || c.starts_with("zh-hant");
                Some(if traditional { Self::ZhTw } else { Self::ZhCn })
            }
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "de" => Some(Self::De),
            "fr" => Some(Self::Fr),
            "es" => Some(Self::Es),
            "ru" => Some(Self::Ru),
            "pt" => Some(Self::Pt),
            _ => None,
        }
    }
}
