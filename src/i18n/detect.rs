//! 语言探测链：环境变量（最高）→ 偏好文件 → 系统 UI 语言 → 简中。

use windows::Win32::Globalization::GetUserDefaultUILanguage;

use super::lang::Lang;
use super::pref;

/// 读取 `RUST_FANCYZONES_LANG`；未设置或无法识别一律视为未设置。
pub(super) fn env_lang() -> Option<Lang> {
    std::env::var("RUST_FANCYZONES_LANG")
        .ok()
        .and_then(|code| Lang::from_code(&code))
}

/// 系统 UI 语言（未支持语言由 `from_langid` 回退简中）。
pub(super) fn system_lang() -> Lang {
    Lang::from_langid(unsafe { GetUserDefaultUILanguage() })
}

/// 进程首次探测：env → 已保存偏好 → 系统语言。
pub(super) fn detect() -> Lang {
    if let Some(lang) = env_lang() {
        return lang;
    }
    if let Some(lang) = pref::load().lang() {
        return lang;
    }
    system_lang()
}
