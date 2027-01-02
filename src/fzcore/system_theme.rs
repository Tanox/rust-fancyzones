//! 系统主题色（`fancyzones_systemTheme`）：近似上游 `UISettings` 的强调色与背景色。
//! 强调色读 `HKCU\Software\Microsoft\Windows\Dwm\AccentColor`（ABGR DWORD），
//! 背景色读浅色/深色主题开关（`AppsUseLightTheme`）。
//! 高对比度主题开启时由 `high_contrast_colors` 给出覆盖配色（优先级高于前两者）。

use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Gdi::{
    GetSysColor, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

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
    // SAFETY: key/value 是本栈帧宽串（NUL 结尾）；data/size 是栈上变量，size 已按 u32 大小填好。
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

/// `COLORREF`（`0x00BBGGRR`）→ `(R, G, B)`，与强调色解析口径一致。
fn colorref_rgb(color: u32) -> (u8, u8, u8) {
    (
        (color & 0xFF) as u8,
        ((color >> 8) & 0xFF) as u8,
        ((color >> 16) & 0xFF) as u8,
    )
}

/// `HIGHCONTRASTW.dwFlags` 是否带 `HCF_HIGHCONTRASTON`。
fn high_contrast_enabled(flags: u32) -> bool {
    flags & HCF_HIGHCONTRASTON.0 != 0
}

/// 高对比度主题下的分区配色：底色取系统窗口色、边框/高亮取系统高亮色、编号取高亮文字色。
pub(super) struct ContrastColors {
    pub(super) fill: (u8, u8, u8),
    pub(super) border: (u8, u8, u8),
    pub(super) highlight: (u8, u8, u8),
    pub(super) number: (u8, u8, u8),
}

/// 高对比度主题下的分区配色；未启用高对比度时返回 `None`。
pub(super) fn high_contrast_colors() -> Option<ContrastColors> {
    let mut hc = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: hc 是栈上 HIGHCONTRASTW 且 cbSize 已按自身大小填好，API 只写这个结构。
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(&mut hc as *mut HIGHCONTRASTW as *mut std::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok();
    if !ok || !high_contrast_enabled(hc.dwFlags.0) {
        return None;
    }
    // SAFETY: GetSysColor 只查询系统配色、不接收指针，也无需释放任何资源。
    let (fill, highlight, number) = unsafe {
        (
            colorref_rgb(GetSysColor(COLOR_WINDOW)),
            colorref_rgb(GetSysColor(COLOR_HIGHLIGHT)),
            colorref_rgb(GetSysColor(COLOR_HIGHLIGHTTEXT)),
        )
    };
    Some(ContrastColors {
        fill,
        border: highlight,
        highlight,
        number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorref_low_byte_is_red() {
        assert_eq!(colorref_rgb(0x0033_2211), (0x11, 0x22, 0x33));
    }

    #[test]
    fn high_contrast_flag_requires_hcf_bit() {
        assert!(high_contrast_enabled(HCF_HIGHCONTRASTON.0));
        assert!(high_contrast_enabled(HCF_HIGHCONTRASTON.0 | 0x8));
        assert!(!high_contrast_enabled(0));
    }
}
