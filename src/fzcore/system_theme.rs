//! 系统主题色（`fancyzones_systemTheme`）：近似上游 `UISettings` 的强调色与背景色。
//! 强调色读 `HKCU\Software\Microsoft\Windows\Dwm\AccentColor`（ABGR DWORD），
//! 背景色读浅色/深色主题开关（`AppsUseLightTheme`）。

use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

use crate::platform;

const ACCENT_KEY: &str = "Software\\Microsoft\\Windows\\Dwm";
const ACCENT_VALUE: &str = "AccentColor";
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
const LIGHT_VALUE: &str = "AppsUseLightTheme";

/// 浅色/深色主题下的窗口背景色（对应 `UIColorType::Background`）。
const LIGHT_BACKGROUND: (u8, u8, u8) = (243, 243, 243);
const DARK_BACKGROUND: (u8, u8, u8) = (0, 0, 0);
/// 读取失败时的系统默认强调色。
const FALLBACK_ACCENT: (u8, u8, u8) = (0, 120, 215);

fn read_dword(key: &str, value: &str) -> Option<u32> {
    let key = platform::wide(key);
    let value = platform::wide(value);
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    (status == ERROR_SUCCESS).then_some(data)
}

/// 返回 `(强调色, 背景色)`（均为 RGB）。
pub(super) fn accent_and_background() -> ((u8, u8, u8), (u8, u8, u8)) {
    // AccentColor 为 0xAABBGGRR：低字节是 R
    let accent = read_dword(ACCENT_KEY, ACCENT_VALUE)
        .map(|v| {
            (
                (v & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                ((v >> 16) & 0xFF) as u8,
            )
        })
        .unwrap_or(FALLBACK_ACCENT);
    let light = read_dword(PERSONALIZE_KEY, LIGHT_VALUE)
        .map(|v| v != 0)
        .unwrap_or(false);
    let background = if light {
        LIGHT_BACKGROUND
    } else {
        DARK_BACKGROUND
    };
    (accent, background)
}
