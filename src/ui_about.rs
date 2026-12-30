//! 设置面板「关于」页：自绘卡片窗口的状态、字体/图标生命周期与文案拆分。
//! 卡片实际绘制见 `ui_about_paint.rs`。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::widgets::{child, hinst};

/// 卡片所在分组下标（与分组高度表、标签页分组表一致）。
pub(super) const GROUP: usize = 10;
/// 卡片文字使用的界面字体。
const FACE: &str = "Microsoft YaHei UI";
/// 应用图标边长（逻辑像素）。
const ICON_SIZE: i32 = 56;

/// 卡片自绘与文本/GDI 小工具的共享模块（`ui_toggle` 复用同一套绘制助手）。
#[path = "ui_about_gdi.rs"]
pub(super) mod gdi;
#[path = "ui_about_paint.rs"]
mod paint;
pub(super) use paint::about_proc;

/// 卡片窗口状态：挂在 `GWLP_USERDATA`，随窗口销毁一并释放。
/// `rows` 是信息区的 (标签, 值)，标签为 `None` 表示原文没有「标签：值」结构。
pub(super) struct AboutState {
    pub(super) title: String,
    pub(super) version: String,
    pub(super) desc: String,
    pub(super) rows: Vec<(Option<String>, String)>,
    pub(super) dpi: u32,
    pub(super) title_font: HFONT,
    pub(super) badge_font: HFONT,
    pub(super) body_font: HFONT,
    pub(super) icon: HICON,
}

impl AboutState {
    /// 文案只在构造时取一次；字体与图标按传入 DPI 建好。
    fn new(dpi: u32) -> Self {
        let mut state = Self {
            title: about_title(),
            version: format!("v{}", env!("CARGO_PKG_VERSION")),
            desc: i18n::t("about_desc").to_string(),
            rows: about_rows(),
            dpi: 0,
            title_font: HFONT::default(),
            badge_font: HFONT::default(),
            body_font: HFONT::default(),
            icon: HICON::default(),
        };
        state.rebuild(dpi);
        state
    }

    /// 释放旧句柄后按新 DPI 重建字体与图标（GDI 对象不可泄漏）。
    fn rebuild(&mut self, dpi: u32) {
        self.release();
        self.dpi = dpi;
        self.title_font = p::font(FACE, 15.0, dpi, true);
        self.badge_font = p::font(FACE, 8.5, dpi, true);
        self.body_font = p::font(FACE, 9.0, dpi, false);
        // 图标优先用 exe 内嵌资源，取不到时回退程序化绘制（句柄同样要销毁）
        let size = scaled(ICON_SIZE, dpi);
        self.icon = crate::icon::app_icon(size);
        if self.icon.0.is_null() {
            self.icon = crate::icon::tray_icon(size);
        }
    }

    /// 释放字体与图标句柄，可重复调用（空句柄上删除只是返回失败，没有副作用）。
    fn release(&mut self) {
        unsafe {
            for font in [self.title_font, self.badge_font, self.body_font] {
                let _ = DeleteObject(font.into());
            }
            let _ = DestroyIcon(self.icon);
        }
        self.title_font = HFONT::default();
        self.badge_font = HFONT::default();
        self.body_font = HFONT::default();
        self.icon = HICON::default();
    }
}

impl Drop for AboutState {
    fn drop(&mut self) {
        self.release();
    }
}

/// 逻辑像素按 DPI 缩放，与 `Form::px` 同一公式。
pub(super) fn scaled(value: i32, dpi: u32) -> i32 {
    (value as f32 * dpi as f32 / 96.0).round() as i32
}

/// 创建卡片窗口并挂上状态；创建失败返回空句柄。
pub(super) fn create(parent: HWND, dpi: u32) -> HWND {
    let hwnd = child(parent, w!("FZAbout"), "", 0, 0, 500 + GROUP, hinst());
    if hwnd.0.is_null() {
        return hwnd;
    }
    let state = Box::new(AboutState::new(dpi));
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
    }
    hwnd
}

/// DPI 变化时重建字体与图标并重绘；DPI 未变时直接返回（幂等）。
pub(super) fn restyle(hwnd: HWND, dpi: u32) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutState;
        if ptr.is_null() || (*ptr).dpi == dpi {
            return;
        }
        (*ptr).rebuild(dpi);
    }
    w32::invalidate(hwnd);
}

/// 标题取 `about_version` 模板里 `{0}` 之前的应用名，取不到时回退字面量。
fn about_title() -> String {
    let head = i18n::t("about_version").split("{0}").next().unwrap_or("");
    match head.trim() {
        "" => "rust-fancyzones".to_string(),
        name => name.to_string(),
    }
}

/// 信息区两行：平台（带架构）与许可，全部复用现有 i18n 词条。
fn about_rows() -> Vec<(Option<String>, String)> {
    let lines = [
        i18n::tf("about_platform", &[std::env::consts::ARCH]),
        i18n::t("about_license").to_string(),
    ];
    lines.iter().map(|line| split_label(line)).collect()
}

/// 在第一个半角/全角冒号处拆成「标签 / 值」；无冒号或任一侧为空时整串当值。
fn split_label(line: &str) -> (Option<String>, String) {
    let cut = line
        .char_indices()
        .find(|(_, ch)| *ch == ':' || *ch == '：')
        .map(|(index, ch)| (index, ch.len_utf8()));
    let Some((index, width)) = cut else {
        return (None, line.trim().to_string());
    };
    let label = line[..index].trim();
    let value = line[index + width..].trim();
    if label.is_empty() || value.is_empty() {
        return (None, line.trim().to_string());
    }
    (Some(label.to_string()), value.to_string())
}

#[cfg(test)]
mod tests {
    use super::split_label;

    /// 四语言真实文案（照抄 i18n 词条，纯字符串，不触碰 Win32）。
    #[test]
    fn splits_label_and_value_for_all_languages() {
        let lines = [
            "平台：Windows x86_64 · 单一独立应用",
            "开源许可：MIT · 第三方声明见 THIRD-PARTY-NOTICES.md",
            "平台：Windows x86_64 · 單一獨立應用程式",
            "開源授權：MIT · 第三方聲明見 THIRD-PARTY-NOTICES.md",
            "Platform: Windows x86_64 · single standalone app",
            "License: MIT · third-party notices in THIRD-PARTY-NOTICES.md",
            "プラットフォーム: Windows x86_64 · 単一スタンドアロン アプリ",
            "ライセンス: MIT · サードパーティ通知は THIRD-PARTY-NOTICES.md",
        ];
        for line in lines {
            let (label, value) = split_label(line);
            let label = label.unwrap_or_default();
            let cut = line.find([':', '：']).unwrap_or(0);
            assert_eq!(label, line[..cut].trim(), "标签拆分错误：{line}");
            assert!(line.ends_with(&value), "值拆分错误：{line}");
            assert!(!value.is_empty() && !label.is_empty(), "{line}");
        }
    }

    #[test]
    fn keeps_line_whole_without_colon_or_with_empty_side() {
        for line in ["no colon here", "：value", "label：", "  :  ", ""] {
            assert_eq!(split_label(line), (None, line.trim().to_string()), "{line}");
        }
    }
}
