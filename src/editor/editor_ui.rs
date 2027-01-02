//! 布局编辑器窗口过程与入口（Win32 原生子控件 + 自绘预览区）。
//! 控件创建与排布见 `editor_ui_controls.rs`，控件事件与保存写回见 `editor_commands.rs`。

#[path = "editor_ui_controls.rs"]
mod controls;
#[path = "editor_hotkey.rs"]
mod hotkey;
#[path = "editor_ui_run.rs"]
mod runner;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::overlay_render::ZoneStyle;

use super::{backbuffer::BackBuffer, data::EditorLayout, params::TargetMonitor};

pub(super) const ID_NAME: usize = 1002;
pub(super) const ID_SPACING: usize = 1003;
pub(super) const ID_SAVE: usize = 1004;
pub(super) const ID_CLOSE: usize = 1005;
pub(super) const ID_NEW: usize = 1006;
pub(super) const ID_DELETE: usize = 1007;
pub(super) const ID_HOTKEY: usize = 1008;
pub(super) const ID_DEFAULTS: usize = 1009;
pub(super) use super::cards::ID_CARDS;

const MAIN_STYLE: u32 = 0x00CE_0000 | 0x0200_0000; // WS_OVERLAPPEDWINDOW 去最大化 + WS_CLIPCHILDREN

/// 编辑器窗口状态（由 GWLP_USERDATA 持有）。
pub(crate) struct Editor {
    pub(super) hwnd: HWND,
    /// 卡片网格控件（见 `editor_cards.rs`）。
    pub(super) cards: HWND,
    pub(super) preview_label: HWND,
    pub(super) name_label: HWND,
    pub(super) spacing_label: HWND,
    pub(super) hotkey_label: HWND,
    pub(super) name_edit: HWND,
    pub(super) spacing_edit: HWND,
    pub(super) hotkey_edit: HWND,
    pub(super) monitor_label: HWND,
    pub(super) status: HWND,
    pub(super) btn_save: HWND,
    pub(super) btn_close: HWND,
    pub(super) btn_new: HWND,
    pub(super) btn_delete: HWND,
    pub(super) btn_defaults: HWND,
    pub(super) hotkey_value: Option<i32>,
    pub(super) hotkey_syncing: bool,
    pub(super) layouts: Vec<EditorLayout>,
    pub(super) selected: Option<usize>,
    pub(super) target: TargetMonitor,
    pub(super) preview_rect: RECT,
    pub(super) scale: f32,
    pub(super) font: HFONT,
    /// 卡片名称与段标题用的粗体（随 DPI 与 `font` 一起重建、一起释放）。
    pub(super) font_bold: HFONT,
    pub(super) style: ZoneStyle,
    /// 预览区离屏双缓冲（位图随客户区尺寸重建，`Drop` 释放 GDI 资源）。
    pub(super) buffer: BackBuffer,
}

/// # Safety
///
/// 窗口过程：只由系统在编辑器窗口类的消息循环里调用；`GWLP_USERDATA` 里的
/// `Box<Editor>` 由创建方放入、`WM_DESTROY` 回收。
unsafe extern "system" fn editor_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Editor;
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let form = &mut *ptr;
    match msg {
        WM_SIZE => {
            form.layout();
            // 版面整体改变：整窗同步重绘一次，新画面一帧到位（不擦底色，靠离屏整帧覆盖）
            form.redraw_all();
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = (640.0 * form.scale).round() as i32;
            info.ptMinTrackSize.y = (420.0 * form.scale).round() as i32;
            LRESULT(0)
        }
        WM_COMMAND => form.on_command(hwnd, wparam),
        WM_DPICHANGED => {
            form.on_dpi_changed(wparam, lparam);
            LRESULT(0)
        }
        m if super::grid_ui::is_pointer_message(m) => form.on_pointer(m, lparam),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            form.paint(hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if !form.font.0.is_null() {
                let _ = DeleteObject(form.font.into());
            }
            if !form.font_bold.0.is_null() {
                let _ = DeleteObject(form.font_bold.into());
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            // 释放 Editor 本体：字体已删，离屏位图与内存 DC 由 BackBuffer 的 Drop 释放
            drop(Box::from_raw(ptr));
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// 创建编辑器窗口并运行消息循环，直到窗口关闭（实现见 `editor_ui_run.rs`）。
pub(crate) fn run() -> i32 {
    runner::run()
}
