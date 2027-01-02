//! Win32 控件结构体的 C 布局定义（ListView / 滚动条 / NMHDR 相关）。

use windows::Win32::Foundation::RECT;
use windows::Win32::UI::Controls::NMHDR;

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
        // SAFETY: `repr(C)` 全整数字段结构体，全 0 是有效值（Win32 约定「未设置」）。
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
        // SAFETY: `repr(C)` 全整数字段结构体，全 0 是有效值（Win32 约定「未设置」）。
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
        // SAFETY: `repr(C)` 结构体，全 0 表示空指针 + 0 下标，系统按「未设置」处理。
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

// ---- 标签控件项目（TCITEMW，按 C 布局）----
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TabItemW {
    pub mask: u32,
    pub dw_state: u32,
    pub dw_state_mask: u32,
    pub psz_text: *mut u16,
    pub cch_text_max: i32,
    pub i_image: i32,
    pub l_param: isize,
}

impl Default for TabItemW {
    fn default() -> Self {
        // SAFETY: `repr(C)` 结构体，全 0 表示空指针 + 0 下标，系统按「未设置」处理。
        unsafe { std::mem::zeroed() }
    }
}
