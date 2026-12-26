//! 设置面板窗口过程与窗口类注册。

use std::ffi::c_void;
use std::sync::atomic::Ordering;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::NMHDR;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::store;
use crate::w32::{self, NmLvCustomDraw};

use super::hotkey::hotkey_proc;
use super::scroll::scroll_proc;
use super::swatch::swatch_proc;
use super::{
    Form, ID_APPLY_LAYOUT, ID_CHECK_UPDATE, ID_CLOSE, ID_COLOR, ID_COLOR_BASE, ID_EDIT,
    ID_INT_BASE, ID_OPEN_CFG, ID_SAVE, ID_TOGGLE_BASE, SETTINGS_HWND, WM_DIRTY,
};

// ------------------------------------------------------------ 窗体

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
            form.dpi = (wparam.0 & 0xFFFF) as u32;
            form.scale = form.dpi as f32 / 96.0;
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
            form.dirty = true;
            LRESULT(0)
        }
        WM_HSCROLL => {
            form.sync_track_label();
            form.dirty = true;
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == ID_SAVE {
                form.save();
            } else if id == ID_CLOSE {
                SendMessageW(hwnd, WM_CLOSE, Some(WPARAM(0)), Some(LPARAM(0)));
            } else if id == ID_CHECK_UPDATE {
                crate::update_ui::request_check(false);
            } else if id == ID_OPEN_CFG {
                let file = store::settings_file();
                if !file.exists() {
                    let _guard = crate::reentry::ModalGuard::enter();
                    p::msg(
                        Some(hwnd),
                        i18n::t("no_settings_yet"),
                        i18n::t("app_title"),
                        MB_OK | MB_ICONWARNING,
                    );
                } else {
                    p::shell_open(&file.to_string_lossy(), None);
                }
            } else if id == ID_COLOR {
                form.pick_color();
            } else if id >= ID_COLOR_BASE
                && id < ID_COLOR_BASE + form.colors.len()
                && code == w32::BN_CLICKED
            {
                form.pick_color_at(id - ID_COLOR_BASE);
            } else if id == ID_APPLY_LAYOUT {
                form.apply_selected_layout();
            } else if (id == ID_EDIT && code == w32::EN_CHANGE)
                || (id >= ID_INT_BASE
                    && id < ID_INT_BASE + form.ints.len()
                    && code == w32::EN_CHANGE)
                || (id >= ID_TOGGLE_BASE && code == w32::BN_CLICKED)
            {
                form.dirty = true;
            }
            LRESULT(0)
        }
        WM_NOTIFY => {
            let header = &*(lparam.0 as *const NMHDR);
            if header.hwndFrom == form.tab {
                if header.code == w32::TCN_SELCHANGE {
                    let index = w32::send(form.tab, w32::TCM_GETCURSEL, 0, 0);
                    if index >= 0 {
                        form.select_tab(index as usize);
                    }
                }
                return LRESULT(0);
            }
            if header.hwndFrom == form.list {
                if header.code == w32::NM_DBLCLK_CODE {
                    form.list_double_click();
                    return LRESULT(0);
                }
                if header.code == w32::NM_CUSTOMDRAW_CODE {
                    let draw = &mut *(lparam.0 as *mut NmLvCustomDraw);
                    if draw.nmcd.dw_draw_stage == w32::CDDS_PREPAINT_VALUE {
                        return LRESULT(w32::CDRF_NOTIFYITEMDRAW);
                    }
                    if draw.nmcd.dw_draw_stage == w32::CDDS_ITEMPREPAINT_VALUE {
                        let index = draw.nmcd.dw_item_spec;
                        if form.gray.get(index).copied().unwrap_or(false) {
                            draw.clr_text = 0x0080_8080;
                            return LRESULT(w32::CDRF_NEWFONT);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            // 模态询问期间释放 &mut Form：重入消息不得再解引用同一指针
            let answer = if form.dirty {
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
            if answer == IDYES {
                form.save();
            }
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            SETTINGS_HWND.store(0, Ordering::SeqCst);
            let _ = DeleteObject(form.font.into());
            let _ = DeleteObject(form.mono.into());
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut c_void);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            FillRect(hdc, &rect, GetSysColorBrush(COLOR_BTNFACE));
            LRESULT(1)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub(super) fn register_classes(inst: HINSTANCE) {
    unsafe {
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let classes: [(&str, WNDPROC); 4] = [
            ("FancyZonesSettingsWnd", Some(form_proc)),
            ("FZScroll", Some(scroll_proc)),
            ("FZHotkey", Some(hotkey_proc)),
            ("FZSwatch", Some(swatch_proc)),
        ];
        for (name, proc) in classes {
            let class_name = p::wide(name);
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
                lpfnWndProc: proc,
                hInstance: inst,
                hCursor: cursor,
                hbrBackground: HBRUSH((COLOR_BTNFACE.0 as isize + 1) as *mut c_void),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc);
        }
    }
}
