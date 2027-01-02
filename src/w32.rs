//! 控件层的最小 Win32 封装：控件样式常量、控件消息号、按 C 布局定义的结构体。
//!
//! windows crate 把这些常量生成为不同的 newtype（WINDOW_STYLE / u32 / i32），
//! 混用时要到处转换，这里统一成 u32 + 一个收口的 `send()`。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::WindowsAndMessaging::*;

// ---- 窗口样式 ----
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;

// ---- 控件样式 ----
pub const BS_PUSHBUTTON: u32 = 0x0000_0000;
pub const BS_OWNERDRAW: u32 = 0x0000_000B;
pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const BS_GROUPBOX: u32 = 0x0000_0007;

pub const ES_NUMBER: u32 = 0x2000;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
/// 单行编辑框的灰色提示文字（`ECM_FIRST + 1`，comctl32 v6 起可用）。
pub const EM_SETCUEBANNER: u32 = 0x1501;

pub const SS_LEFT: u32 = 0x0000_0000;
pub const LBS_NOTIFY: u32 = 0x0001;
pub const LVS_REPORT: u32 = 0x0001;
pub const LVS_SINGLESEL: u32 = 0x0004;
pub const LVS_SHOWSELALWAYS: u32 = 0x0008;
pub const TBS_AUTOTICKS: u32 = 0x0001;
pub const TBS_HORZ: u32 = 0x0000;

pub fn style(bits: u32) -> WINDOW_STYLE {
    WINDOW_STYLE(bits)
}

/// 滚动偏移钳制到 `[0, content_h - view_h]`（内容比视口矮时只能滚 0）。
/// 设置面板分页与编辑器卡片列表共用同一份实现。
pub fn clamp_scroll(scroll: i32, content_h: i32, view_h: i32) -> i32 {
    scroll.clamp(0, (content_h - view_h).max(0))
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
pub const LVM_SETCOLUMNW: u32 = 0x1060;
pub const LVM_INSERTITEMW: u32 = LVM_FIRST + 77;
pub const LVM_INSERTCOLUMNW: u32 = LVM_FIRST + 97;
pub const LVM_SETITEMTEXTW: u32 = LVM_FIRST + 116;
pub const LVM_GETNEXTITEM: u32 = LVM_FIRST + 12;
pub const LVM_DELETEALLITEMS: u32 = LVM_FIRST + 9;
pub const LVM_GETITEMCOUNT: u32 = LVM_FIRST + 4;
pub const LVM_DELETEITEM: u32 = LVM_FIRST + 8;
pub const LVM_GETITEMTEXTW: u32 = LVM_FIRST + 115;
pub const LVNI_SELECTED: isize = 0x0002;

pub const LB_ADDSTRING: u32 = 0x0180;
pub const LB_RESETCONTENT: u32 = 0x0182;
pub const LB_GETCURSEL: u32 = 0x0188;

pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_RESETCONTENT: u32 = 0x014B;
pub const CB_SETCURSEL: u32 = 0x014E;
/// 组合框下拉列表的最小宽度（`wParam` 为像素）：语言自名较长，需放宽。
pub const CB_SETDROPPEDWIDTH: u32 = 0x0160;
pub const CBN_SELCHANGE: u32 = 1;

// ---- 标签控件（SysTabControl32）----
pub const TCM_INSERTITEM: u32 = 4926;
/// 原地替换某个页签的 `TCITEMW`（改标题文本，不删插条目、不改选中页）。
pub const TCM_SETITEMW: u32 = 0x1306;
pub const TCM_GETCURSEL: u32 = 4875;
pub const TCN_SELCHANGE: u32 = 4294966745;
pub const TCIF_TEXT: u32 = 1;

pub const LVS_EX_FULLROWSELECT: u32 = 0x0000_0020;

pub const LVIF_TEXT: u32 = 0x0001;
pub const LVCF_WIDTH: u32 = 0x0002;
pub const LVCF_TEXT: u32 = 0x0004;
pub const LVCF_SUBITEM: u32 = 0x0008;

pub const EN_CHANGE: u32 = 0x0300;
pub const EN_KILLFOCUS: u32 = 0x0700;
pub const BN_CLICKED: u32 = 0;

// ---- 自绘控件（WM_DRAWITEM）----
pub const WM_DRAWITEM: u32 = 0x002B;
pub const ODT_BUTTON: u32 = 4;
pub const ODS_SELECTED: u32 = 1;
pub const ODS_DISABLED: u32 = 4;
pub const ODS_FOCUS: u32 = 16;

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
    // SAFETY: 同步投递到 `hwnd`（同线程窗口过程），`wparam`/`lparam` 由调用方按消息约定给出；
    // 句柄失效时返回 0。
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))).0 }
}

pub fn post(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) {
    // SAFETY: 异步投递，不接管句柄所有权；窗口已销毁时返回失败并被忽略。
    unsafe {
        let _ = PostMessageW(Some(hwnd), msg, WPARAM(wparam), LPARAM(lparam));
    }
}

pub fn invalidate(hwnd: HWND) {
    // SAFETY: `None` 表示整片客户区失效，只标脏不立刻重画；句柄失效时失败被忽略。
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
}

pub use crate::w32_types::*;
