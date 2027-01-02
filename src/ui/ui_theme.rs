//! 面板暗色主题：系统浅色/深色开关 + 自绘部分的统一调色板与缓存画刷。
//!
//! 覆盖范围只限自绘：分组框、自绘开关、关于页卡片、面板与滚动容器底色、
//! 静态文本与输入框配色。原生按钮/下拉/列表/页签的外观仍由系统主题绘制
//! （深色化需要 uxtheme 未公开入口）。主题在首次取用时检测一次，
//! 切换系统主题后需重新打开面板才生效。浅色下调色板直接取系统颜色，外观不变。

use std::ffi::c_void;
use std::sync::OnceLock;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, ERROR_SUCCESS, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DrawTextW, GetSysColor, SelectObject, SetBkMode, SetTextColor, COLOR_3DLIGHT,
    COLOR_3DSHADOW, COLOR_BTNFACE, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
    COLOR_WINDOW, COLOR_WINDOWTEXT, HBRUSH, HDC, HFONT, SYS_COLOR_INDEX, TRANSPARENT,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

use crate::platform as p;
use crate::w32;

const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
const LIGHT_VALUE: &str = "AppsUseLightTheme";

// 暗色调色板（`COLORREF`，`0x00BBGGRR`：低字节是 R）
const DARK_PANEL: u32 = 0x0020_2020;
const DARK_GROUP: u32 = 0x002B_2B2B;
const DARK_SHEET: u32 = 0x0026_2626;
const DARK_FIELD: u32 = 0x0016_1616;
const DARK_EDGE: u32 = 0x0055_5555;
const DARK_DIVIDER: u32 = 0x003A_3A3A;
const DARK_TEXT: u32 = 0x00E6_E6E6;
const DARK_MUTED: u32 = 0x0099_9999;
/// 强调色 #4C8BF5（蓝）。
const DARK_ACCENT: u32 = 0x00F5_8B4C;
const DARK_ON_ACCENT: u32 = 0x00FF_FFFF;
const DARK_HANDLE: u32 = 0x00D0_D0D0;

/// 自绘配色（浅色取系统颜色，暗色取上方常量）。
pub(super) struct Palette {
    /// 面板与滚动容器底色。
    pub(super) panel: u32,
    /// 分组框底色。
    pub(super) group: u32,
    /// 关于页卡片底色。
    pub(super) sheet: u32,
    /// 输入框底色。
    pub(super) field: u32,
    /// 描边。
    pub(super) edge: u32,
    /// 分隔线。
    pub(super) divider: u32,
    /// 正文。
    pub(super) text: u32,
    /// 次要文字。
    pub(super) muted: u32,
    /// 强调色：开关开启态、焦点框、版本徽标。
    pub(super) accent: u32,
    /// 强调色上的文字与滑块。
    pub(super) on_accent: u32,
    /// 开关关闭态滑块。
    pub(super) handle: u32,
    /// 是否暗色主题。
    pub(super) dark: bool,
}

impl Palette {
    fn light() -> Self {
        Self {
            panel: sys(COLOR_BTNFACE),
            group: sys(COLOR_BTNFACE),
            sheet: sys(COLOR_WINDOW),
            field: sys(COLOR_WINDOW),
            edge: sys(COLOR_3DSHADOW),
            divider: sys(COLOR_3DLIGHT),
            text: sys(COLOR_WINDOWTEXT),
            muted: sys(COLOR_GRAYTEXT),
            accent: sys(COLOR_HIGHLIGHT),
            on_accent: sys(COLOR_HIGHLIGHTTEXT),
            handle: sys(COLOR_WINDOW),
            dark: false,
        }
    }

    fn dark() -> Self {
        Self {
            panel: DARK_PANEL,
            group: DARK_GROUP,
            sheet: DARK_SHEET,
            field: DARK_FIELD,
            edge: DARK_EDGE,
            divider: DARK_DIVIDER,
            text: DARK_TEXT,
            muted: DARK_MUTED,
            accent: DARK_ACCENT,
            on_accent: DARK_ON_ACCENT,
            handle: DARK_HANDLE,
            dark: true,
        }
    }
}

/// `GetSysColor` 的薄包装。
fn sys(tone: SYS_COLOR_INDEX) -> u32 {
    // SAFETY: GetSysColor 只查系统配色，不收指针、不分配资源。
    unsafe { GetSysColor(tone) }
}

/// 系统是否处于深色主题（读 `AppsUseLightTheme`，读不到按浅色处理）。
fn dark_enabled() -> bool {
    let key = p::wide(PERSONALIZE_KEY);
    let value = p::wide(LIGHT_VALUE);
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
    status == ERROR_SUCCESS && data == 0
}

/// 当前调色板（进程内只检测一次）。
pub(super) fn palette() -> &'static Palette {
    static PALETTE: OnceLock<Palette> = OnceLock::new();
    PALETTE.get_or_init(|| {
        if dark_enabled() {
            Palette::dark()
        } else {
            Palette::light()
        }
    })
}

/// 面板底色画刷（缓存，进程内复用）。
pub(super) fn background_brush() -> HBRUSH {
    static BRUSH: OnceLock<usize> = OnceLock::new();
    brush(&BRUSH, palette().panel)
}

/// 输入框底色画刷（缓存，进程内复用）。
pub(super) fn field_brush() -> HBRUSH {
    static BRUSH: OnceLock<usize> = OnceLock::new();
    brush(&BRUSH, palette().field)
}

/// 分组框底色画刷：组内静态文本、开关都挂在这个底色上（暗色下与面板底色不同）。
pub(super) fn group_brush() -> HBRUSH {
    static BRUSH: OnceLock<usize> = OnceLock::new();
    brush(&BRUSH, palette().group)
}

/// 取（必要时创建）指定颜色的实心画刷；句柄随进程存活，由系统回收。
fn brush(slot: &'static OnceLock<usize>, color: u32) -> HBRUSH {
    let raw = *slot.get_or_init(|| {
        // SAFETY: 纯创建调用，无指针入参；失败时句柄为 0，调用方按「无底色」处理。
        unsafe { CreateSolidBrush(COLORREF(color)).0 as usize }
    });
    HBRUSH(raw as *mut c_void)
}

/// 用指定字体与颜色画文本（系统色下标表达不了暗色调色板，故这里直接给 `COLORREF`）。
///
/// # Safety
/// `hdc` 必须是调用方持有且未释放的 DC；`font` 须有效，本函数只借用不删除。
pub(super) unsafe fn text(hdc: HDC, font: HFONT, color: u32, s: &str, mut rc: RECT, flags: u32) {
    let old = SelectObject(hdc, font.into());
    let _ = SetBkMode(hdc, TRANSPARENT);
    let _ = SetTextColor(hdc, COLORREF(color));
    let mut buf: Vec<u16> = s.encode_utf16().collect();
    DrawTextW(hdc, &mut buf, &mut rc, w32::draw_text_format(flags));
    SelectObject(hdc, old);
}

#[cfg(test)]
#[path = "ui_theme_tests.rs"]
mod tests;
