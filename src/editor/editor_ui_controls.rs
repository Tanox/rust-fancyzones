//! 编辑器窗口子控件创建（卡片网格、预览标签、编辑框、按钮）与窗口类注册。
//! 控件落位见 `editor_ui_layout.rs`，控件状态同步见 `editor_cards_sync.rs`。

use std::ffi::c_void;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::super::{cards, cards_api, cards_window};
use super::{Editor, ID_CLOSE, ID_DEFAULTS, ID_DELETE, ID_NAME, ID_NEW, ID_SAVE, ID_SPACING};

/// 注册编辑器窗口类（`editor_proc` 定义在父模块）。
/// 不带 `CS_HREDRAW | CS_VREDRAW`：尺寸变化时整窗重绘改由 `WM_SIZE` 里同步做一次（双缓冲整帧），
/// 避免系统在拖动边框过程中反复整窗失效导致的闪烁。
pub(super) fn register(inst: HINSTANCE) -> bool {
    // SAFETY: `WNDCLASSEXW` 在本栈帧构造，类名宽串活到 `RegisterClassExW` 返回；
    // 实例句柄由调用方给出，注册只读结构体。
    unsafe {
        let class_name = p::wide(crate::role::EDITOR_WINDOW_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(super::editor_proc),
            hInstance: inst,
            hIcon: crate::icon::app_icon(GetSystemMetrics(SM_CXICON)),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIconSm: crate::icon::app_icon(GetSystemMetrics(SM_CXSMICON)),
            ..Default::default()
        };
        RegisterClassExW(&wc) != 0
    }
}

const WS_BORDER: u32 = 0x0080_0000;
const ES_AUTOHSCROLL: u32 = 0x0000_0080;
const EDIT_STYLE: u32 = ES_AUTOHSCROLL | WS_BORDER | w32::WS_TABSTOP;
const BUTTON_STYLE: u32 = w32::BS_PUSHBUTTON | w32::WS_TABSTOP;

impl Editor {
    /// 建全部子控件并首次装载布局：卡片控件字体随主窗口字体下发，`font_bold` 只给卡片用。
    pub(super) fn build(&mut self, inst: HINSTANCE) {
        let hwnd = self.hwnd;
        let label = move |text: &str| p::child_window(hwnd, w!("STATIC"), text, 0, 0, 0, inst);
        self.preview_label = label(i18n::t("editor_preview"));
        self.name_label = label(i18n::t("editor_name"));
        self.spacing_label = label(i18n::t("editor_spacing"));
        self.monitor_label = label(&i18n::tf("editor_monitor", &[&self.target.label]));
        self.status = label("");
        self.cards = cards_window::create(hwnd, cards::ID_CARDS, inst);
        self.name_edit = p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_NAME, inst);
        self.spacing_edit = p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_SPACING, inst);
        self.build_hotkey(inst);
        self.btn_save = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_save"),
            BUTTON_STYLE,
            0,
            ID_SAVE,
            inst,
        );
        self.btn_close = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_close"),
            BUTTON_STYLE,
            0,
            ID_CLOSE,
            inst,
        );
        self.btn_new = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_new"),
            BUTTON_STYLE,
            0,
            ID_NEW,
            inst,
        );
        self.btn_delete = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_delete"),
            BUTTON_STYLE,
            0,
            ID_DELETE,
            inst,
        );
        self.btn_defaults = p::child_window(
            hwnd,
            w!("BUTTON"),
            i18n::t("editor_defaults"),
            BUTTON_STYLE,
            0,
            ID_DEFAULTS,
            inst,
        );
        let controls = [
            self.preview_label,
            self.name_label,
            self.spacing_label,
            self.monitor_label,
            self.status,
            self.name_edit,
            self.spacing_edit,
            self.btn_save,
            self.btn_close,
            self.btn_new,
            self.btn_delete,
            self.btn_defaults,
        ];
        for ctrl in controls {
            p::set_font(ctrl, self.font);
        }
        // 卡片控件是自绘窗口类，字体句柄由它自己保存（不走 WM_SETFONT）
        cards_api::set_font(self.cards, self.font, self.font_bold);
        cards_api::set_style(self.cards, self.style.clone());
        self.reload_layouts(None);
        // 打开时停在顶部（模板段），已选中的自定义卡靠滚动条/键盘再看
        cards_api::scroll_to_top(self.cards);
    }
}
