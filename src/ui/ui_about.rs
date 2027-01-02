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
const FACE: &str = crate::draw_util::FONT_FACE;
/// 应用图标边长（逻辑像素）。
const ICON_SIZE: i32 = 56;

/// 卡片自绘与文本/GDI 小工具的共享模块（`ui_toggle` 复用同一套绘制助手）。
#[path = "ui_about_gdi.rs"]
pub(super) mod gdi;
#[path = "ui_about_paint.rs"]
mod paint;
#[path = "ui_about_text.rs"]
mod text;
pub(super) use paint::about_proc;
use text::{about_rows, about_title};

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
        // SAFETY: 三个字体与图标句柄都是 `AboutState` 自己创建的，这里只删一次；
        // 空句柄上删除返回失败、无副作用，故可随 `restyle` 重复调用。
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
    crate::draw_util::scaled(dpi, value)
}

/// 创建卡片窗口并挂上状态；创建失败返回空句柄。
pub(super) fn create(parent: HWND, dpi: u32) -> HWND {
    let hwnd = child(parent, w!("FZAbout"), "", 0, 0, 500 + GROUP, hinst());
    if hwnd.0.is_null() {
        return hwnd;
    }
    let state = Box::new(AboutState::new(dpi));
    // SAFETY: 刚 `Box::new` 的状态用 `into_raw` 交接给窗口，回收在 `FZAbout` 的
    // `WM_DESTROY`（`release` + `Box::from_raw`），只回收一次。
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
    // SAFETY: 指针由 `create` 存入、随窗口存活；先判空再只读 `dpi`，不越界。
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutState;
        if ptr.is_null() || (*ptr).dpi == dpi {
            return;
        }
        (*ptr).rebuild(dpi);
    }
    w32::invalidate(hwnd);
}

/// 语言切换后重取卡片文案（标题/描述/信息行）并重绘；字体与图标保持不动。
pub(super) fn retranslate(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    // SAFETY: 同 `restyle`：指针归窗口所有，先判空后只做字段读写与重绘。
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutState;
        if ptr.is_null() {
            return;
        }
        let state = &mut *ptr;
        state.title = about_title();
        state.desc = i18n::t("about_desc").to_string();
        state.rows = about_rows();
    }
    w32::invalidate(hwnd);
}
