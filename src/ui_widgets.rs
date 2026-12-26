//! 控件辅助：实例句柄、子控件创建、列表行插入、窗口文字读取与颜色解析。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::w32::{self, LvItemW};

pub(super) fn hinst() -> HINSTANCE {
    unsafe { HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0) }
}

pub(super) fn child(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    style_bits: u32,
    ex: u32,
    id: usize,
    inst: HINSTANCE,
) -> HWND {
    let text_w = p::wide(text);
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(ex),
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

pub(super) fn insert_row(list: HWND, index: usize, cells: &[&str]) {
    if cells.is_empty() {
        return;
    }
    let mut first: Vec<u16> = cells[0].encode_utf16().chain(std::iter::once(0)).collect();
    let item = LvItemW {
        mask: w32::LVIF_TEXT,
        i_item: index as i32,
        i_sub_item: 0,
        psz_text: first.as_mut_ptr(),
        ..Default::default()
    };
    w32::send(list, w32::LVM_INSERTITEMW, 0, &item as *const _ as isize);

    for (sub, text) in cells.iter().enumerate().skip(1) {
        let mut buf: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let sub_item = LvItemW {
            i_sub_item: sub as i32,
            psz_text: buf.as_mut_ptr(),
            ..Default::default()
        };
        w32::send(
            list,
            w32::LVM_SETITEMTEXTW,
            index,
            &sub_item as *const _ as isize,
        );
    }
}

pub(super) fn window_text(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..copied as usize])
}

pub(super) fn parse_color(text: &str) -> COLORREF {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(value) = u32::from_str_radix(hex, 16) {
            let r = (value >> 16) & 0xFF;
            let g = (value >> 8) & 0xFF;
            let b = value & 0xFF;
            return COLORREF(r | (g << 8) | (b << 16));
        }
    }
    // 默认 #008CFF
    COLORREF(0x00FF_8C00)
}
