//! 控件层的最小 Win32 封装：控件样式常量、控件消息号、按 C 布局定义的结构体。
//!
//! windows crate 把这些常量生成为不同的 newtype（WINDOW_STYLE / u32 / i32），
//! 混用时要到处转换，这里统一成 u32 + 一个收口的 `send()`。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::Controls::NMHDR;
use windows::Win32::UI::WindowsAndMessaging::*;

// ---- 窗口样式 ----
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;

// ---- 控件样式 ----
pub const BS_PUSHBUTTON: u32 = 0x0000_0000;
pub const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
pub const BS_GROUPBOX: u32 = 0x0000_0007;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_WANTRETURN: u32 = 0x1000;
pub const SS_LEFT: u32 = 0x0000_0000;
pub const LVS_REPORT: u32 = 0x0001;
pub const LVS_SINGLESEL: u32 = 0x0004;
pub const LVS_SHOWSELALWAYS: u32 = 0x0008;
pub const TBS_AUTOTICKS: u32 = 0x0001;
pub const TBS_HORZ: u32 = 0x0000;

pub fn style(bits: u32) -> WINDOW_STYLE {
    WINDOW_STYLE(bits)
}

// ---- 控件消息 ----
pub const WM_USER: u32 = 0x0400;
pub const LVM_FIRST: u32 = 0x1000;
pub const LVM_GETHEADER: u32 = LVM_FIRST + 31;

pub const TBM_SETPOS: u32 = WM_USER + 5;
pub const TBM_GETPOS: u32 = WM_USER;
pub const TBM_SETRANGE: u32 = WM_USER + 6;
pub const TBM_SETTICFREQ: u32 = WM_USER + 19;

pub const LVM_SETEXTENDEDLISTVIEWSTYLE: u32 = LVM_FIRST + 54;
pub const LVM_INSERTITEMW: u32 = LVM_FIRST + 77;
pub const LVM_INSERTCOLUMNW: u32 = LVM_FIRST + 97;
pub const LVM_SETITEMTEXTW: u32 = LVM_FIRST + 116;

pub const LVS_EX_FULLROWSELECT: u32 = 0x0000_0020;

pub const LVIF_TEXT: u32 = 0x0001;
pub const LVCF_WIDTH: u32 = 0x0002;
pub const LVCF_TEXT: u32 = 0x0004;
pub const LVCF_SUBITEM: u32 = 0x0008;

pub const EN_CHANGE: u32 = 0x0300;
pub const BN_CLICKED: u32 = 0;
pub const BST_CHECKED_VALUE: isize = 1;

pub const NM_CUSTOMDRAW_CODE: u32 = 0xFFFF_FFF4;
pub const NM_DBLCLK_CODE: u32 = 0xFFFF_FFFE;
pub const CDDS_PREPAINT_VALUE: u32 = 0x0000_0001;
pub const CDDS_ITEMPREPAINT_VALUE: u32 = 0x0001_0001;
pub const CDRF_NOTIFYITEMDRAW: isize = 0x20;
pub const CDRF_NEWFONT: isize = 0x02;

pub const SIF_RANGE: u32 = 0x0001;
pub const SIF_PAGE: u32 = 0x0002;
pub const SIF_POS: u32 = 0x0004;
pub const SIF_TRACKPOS: u32 = 0x0010;

// ---- DrawText ----
pub const DT_LEFT: u32 = 0x0000;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_END_ELLIPSIS: u32 = 0x8000;

pub fn draw_text_format(bits: u32) -> windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT {
    windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT(bits)
}

pub fn send(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))).0 }
}

pub fn post(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), msg, WPARAM(wparam), LPARAM(lparam));
    }
}

pub fn invalidate(hwnd: HWND) {
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
}

// ---- 按 C 布局的结构体 ----
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScrollInfo {
    pub cb_size: u32,
    pub f_mask: u32,
    pub n_min: i32,
    pub n_max: i32,
    pub n_page: u32,
    pub n_pos: i32,
    pub n_track_pos: i32,
}

impl Default for ScrollInfo {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LvColumnW {
    pub mask: u32,
    pub fmt: i32,
    pub cx: i32,
    pub psz_text: *mut u16,
    pub cch_text_max: i32,
    pub i_sub_item: i32,
    pub i_image: i32,
    pub i_order: i32,
    pub cx_min: i32,
    pub cx_default: i32,
    pub cx_ideal: i32,
}

impl Default for LvColumnW {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LvItemW {
    pub mask: u32,
    pub i_item: i32,
    pub i_sub_item: i32,
    pub state: u32,
    pub state_mask: u32,
    pub psz_text: *mut u16,
    pub cch_text_max: i32,
    pub i_image: i32,
    pub l_param: isize,
    pub i_indent: i32,
    pub i_group_id: i32,
    pub c_columns: u32,
    pub pu_columns: *mut u32,
    pub pi_col_fmt: *mut u32,
    pub i_group: i32,
}

impl Default for LvItemW {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmCustomDraw {
    pub hdr: NMHDR,
    pub dw_draw_stage: u32,
    pub hdc: windows::Win32::Graphics::Gdi::HDC,
    pub rc: RECT,
    pub dw_item_spec: usize,
    pub u_item_state: u32,
    pub l_item_param: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NmLvCustomDraw {
    pub nmcd: NmCustomDraw,
    pub clr_text: u32,
    pub clr_text_bk: u32,
    pub i_sub_item: i32,
    pub dw_item_type: u32,
    pub clr_face: u32,
    pub i_icon_effect: i32,
    pub i_icon_phase: i32,
    pub i_part_id: i32,
    pub i_state_id: i32,
    pub rc_text: RECT,
    pub u_align: u32,
}
