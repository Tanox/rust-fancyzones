//! 控件辅助：实例句柄、子控件创建、列表行插入、窗口文字读取与颜色解析。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::w32::{self, LvItemW};

pub struct ColorField {
    pub id: &'static str,
    pub swatch: HWND,
    pub color: String,
}

/// 控件在所属分组内的位置与尺寸（逻辑像素，由 `ui_form_layout` 按 DPI 换算）。
pub struct Placement {
    pub hwnd: HWND,
    pub group: usize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub stretch: bool,
}

pub struct IntField {
    pub id: &'static str,
    pub edit: HWND,
    pub default: i32,
    pub min: i32,
    pub max: i32,
}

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
    crate::platform::child_window(parent, class, text, style_bits, ex, id, inst)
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
    // 默认 #008CFF；解析规则与本体设置共用
    let (r, g, b) = crate::fzcore::settings::parse_color(text, (0, 140, 255));
    COLORREF(r as u32 | ((g as u32) << 8) | ((b as u32) << 16))
}
