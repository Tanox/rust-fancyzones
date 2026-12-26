//! 进度窗口控件辅助：子控件创建、文字更新、进度刷新与取消请求。

use std::ffi::c_void;
use std::sync::atomic::Ordering;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::ProgressWnd;

const PBM_SETPOS: u32 = 0x0402;

pub(super) fn child(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    style_bits: u32,
    id: usize,
    inst: HINSTANCE,
) -> HWND {
    let text_w = p::wide(text);
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(text_w.as_ptr()),
            w32::style(style_bits | w32::WS_CHILD | w32::WS_VISIBLE | w32::WS_CLIPSIBLINGS),
            0,
            0,
            10,
            10,
            Some(parent),
            Some(HMENU(id as *mut c_void)),
            Some(inst),
            None,
        )
        .unwrap_or_default()
    }
}

fn set_text(hwnd: HWND, text: &str) {
    let wide = p::wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(wide.as_ptr()));
    }
}

pub(super) fn refresh(state: &ProgressWnd) {
    let phase = state.shared.phase.load(Ordering::SeqCst);
    let version = &state.shared.version;
    let (text, pos) = match phase {
        1 => {
            let transferred = state.shared.downloaded.load(Ordering::SeqCst);
            let total = state.shared.total.load(Ordering::SeqCst);
            match (
                transferred.saturating_mul(100).checked_div(total),
                transferred.saturating_mul(1000).checked_div(total),
            ) {
                (Some(pct), Some(pos)) => (
                    i18n::tf(
                        "update_phase_download_pct",
                        &[version, &pct.min(100).to_string()],
                    ),
                    pos.min(1000) as usize,
                ),
                _ => (i18n::tf("update_phase_download", &[version]), 0),
            }
        }
        2 => (i18n::t("update_phase_verify").to_string(), 1000),
        3 => (i18n::t("update_phase_extract").to_string(), 1000),
        4 => (i18n::t("update_phase_prepare").to_string(), 1000),
        _ => (i18n::t("update_phase_prepare").to_string(), 0),
    };
    set_text(state.label, &text);
    w32::send(state.bar, PBM_SETPOS, pos, 0);
}

pub(super) fn request_cancel(state: &mut ProgressWnd) {
    if state.cancel_requested {
        return;
    }
    state.cancel_requested = true;
    state.shared.cancel.store(true, Ordering::SeqCst);
    set_text(state.cancel, i18n::t("update_btn_canceling"));
    w32::send(state.cancel, WM_ENABLE, 0, 0);
}
