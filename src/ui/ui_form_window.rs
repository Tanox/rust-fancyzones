//! 设置面板窗口过程（窗口类注册见 `ui_classes.rs`）。

use std::ffi::c_void;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::{toggle, Form, SETTINGS_HWND, WM_DIRTY, WM_RETRANSLATE};

#[path = "ui_form_events.rs"]
mod events;
use events::{handle_command, handle_notify};

// ------------------------------------------------------------ 窗体

/// # Safety
/// 由系统按窗口类注册的 `lpfnWndProc` 调用：`hwnd` 是设置面板主窗口，
/// `GWLP_USERDATA` 要么为 0、要么是 `WM_CREATE` 里交接的 `Form`，只在同一线程访问。
pub(super) unsafe extern "system" fn form_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // 模态对话框期间会重入派发消息：此时不得再构造 &mut Form（别名 UB）
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Form;
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let form = &mut *ptr;

    match msg {
        WM_SIZE => {
            form.layout();
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam.0 as *mut MINMAXINFO);
            info.ptMinTrackSize.x = form.px(480);
            info.ptMinTrackSize.y = form.px(320);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let old_dpi = form.metrics.dpi;
            form.metrics.dpi = (wparam.0 & 0xFFFF) as u32;
            form.metrics.scale = crate::draw_util::dpi_scale(form.metrics.dpi);
            form.rescale_scroll(old_dpi, form.metrics.dpi);
            form.restyle();
            let rect = &*(lparam.0 as *const RECT);
            let _ = SetWindowPos(
                hwnd,
                None,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            form.layout();
            LRESULT(0)
        }
        WM_DIRTY => {
            form.data.dirty = true;
            LRESULT(0)
        }
        WM_RETRANSLATE => {
            // 托盘切语言后由 `ui::refresh_language` 投递：原地换文案，不动值
            form.retranslate();
            LRESULT(0)
        }
        WM_COMMAND => handle_command(form, hwnd, wparam),
        WM_NOTIFY => handle_notify(form, lparam),
        w32::WM_DRAWITEM => {
            // 自绘开关的绘制请求：滚动容器把消息转交到这里（控件挂在 scroll 下）
            let draw = &*(lparam.0 as *const DRAWITEMSTRUCT);
            if draw.CtlType.0 == w32::ODT_BUTTON {
                toggle::draw(draw);
                LRESULT(1)
            } else {
                LRESULT(0)
            }
        }
        WM_HSCROLL => {
            form.sync_track_label();
            form.data.dirty = true;
            LRESULT(0)
        }
        WM_CLOSE => {
            // 模态询问期间释放 &mut Form：重入消息不得再解引用同一指针
            let answer = if form.data.dirty {
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    Some(hwnd),
                    i18n::t("unsaved_ask"),
                    i18n::t("app_title"),
                    MB_YESNOCANCEL | MB_ICONQUESTION,
                )
            } else {
                IDNO
            };
            if answer == IDCANCEL {
                return LRESULT(0);
            }
            if answer == IDYES && !form.save() {
                // 保存失败（热键冲突/写盘失败）不销毁窗口，保留未保存内容供用户处理
                return LRESULT(0);
            }
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            SETTINGS_HWND.clear();
            if !form.controls.tip.0.is_null() {
                let _ = DestroyWindow(form.controls.tip);
            }
            let _ = DeleteObject(form.metrics.font.into());

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let _ = FillRect(hdc, &rect, super::theme::background_brush());
            LRESULT(1)
        }
        // 底栏搜索框直接挂在主窗体上（滚动容器之外的子控件），配色走这里
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let th = super::theme::palette();
            let _ = SetBkMode(hdc, OPAQUE);
            let _ = SetBkColor(hdc, COLORREF(th.field));
            let _ = SetTextColor(hdc, COLORREF(th.text));
            LRESULT(super::theme::field_brush().0 as isize)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
