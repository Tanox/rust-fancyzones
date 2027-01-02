//! 设置面板自绘分组框：圆角边框 + 粗体标题 + 折叠箭头，点标题条折叠/展开该分组。
//!
//! 原生 `BS_GROUPBOX` 点不出通知、也无法自绘，因此改由本模块把每个分组框子类化：
//! `WM_PAINT` 全部自己画（配色统一走 `ui_theme` 调色板，见 `ui_group_paint`），
//! `WM_LBUTTONUP` 落在标题条上就切换折叠。折叠状态存在分组窗自身的窗口属性里，
//! 绘制过程因此不必回读 `Form`；排版只按属性隐藏组内控件、把高度收成标题条。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::draw_util::scaled;
use crate::platform as p;

use super::Form;

/// 分组框控件 id 起点：第 `i` 个分组的 id 是 `ID_BASE + i`（排版与折叠都靠它反查下标）。
pub(super) const ID_BASE: i32 = 500;
/// 折叠后只剩标题条的高度（逻辑像素）。
pub(super) const TITLE_H: i32 = 30;
/// 标题条内边距、箭头宽度与标题相对框顶的下移量（逻辑像素）。
pub(super) const PAD_LEFT: i32 = 12;
pub(super) const PAD_RIGHT: i32 = 10;
pub(super) const ARROW_W: i32 = 14;
pub(super) const TITLE_TOP: i32 = 4;

/// 分组当前应有的高度（逻辑像素）：折叠后只剩标题条。
pub(super) fn height_for(collapsed: bool, logical: i32) -> i32 {
    if collapsed {
        TITLE_H
    } else {
        logical
    }
}

/// 由控件 id 反查分组下标（非分组框返回 `None`）。
pub(super) fn group_index(id: i32) -> Option<usize> {
    let index = id - ID_BASE;
    (index >= 0).then_some(index as usize)
}

/// 点击是否落在标题条上（`y` 为客户端坐标，`band` 为已缩放的标题条高度）。
pub(super) fn in_title(y: i32, band: i32) -> bool {
    y >= 0 && y < band
}

/// 分组窗是否处于折叠状态（无属性即展开）。
///
/// # Safety
/// `hwnd` 若是无效句柄，`GetPropW` 返回 NULL，按展开处理。
pub(super) unsafe fn is_collapsed(hwnd: HWND) -> bool {
    !hwnd.0.is_null() && !GetPropW(hwnd, w!("FZCollapsed")).0.is_null()
}

/// 写入 / 清除折叠标记（属性存在即折叠），并让分组框立刻重画箭头。
///
/// # Safety
/// `hwnd` 必须是本线程内有效的本节自绘分组框。
unsafe fn set_collapsed(hwnd: HWND, collapsed: bool) {
    let mark = if collapsed {
        Some(HANDLE(std::ptr::dangling_mut()))
    } else {
        None
    };
    let _ = SetPropW(hwnd, w!("FZCollapsed"), mark);
    let _ = InvalidateRect(Some(hwnd), None, true);
}

impl Form {
    /// 分组是否折叠；句柄缺失（构建期）时按展开处理。
    pub(super) fn group_collapsed(&self, group: usize) -> bool {
        match self.rows.groups.get(group) {
            // SAFETY: 句柄来自本窗体自己的分组框；只查询窗口属性。
            Some(hwnd) => unsafe { is_collapsed(*hwnd) },
            None => false,
        }
    }

    /// 分组当前高度（逻辑像素）：折叠后只剩标题条，组内控件随之让位。
    pub(super) fn group_height_logical(&self, group: usize) -> i32 {
        let logical = self.rows.group_defs.get(group).map(|d| d.1).unwrap_or(0);
        height_for(self.group_collapsed(group), logical)
    }

    /// 折叠 / 展开一个分组并重排当前页（滚动范围随之重算）。
    pub(super) fn toggle_group(&mut self, group: usize) {
        let Some(hwnd) = self.rows.groups.get(group).copied() else {
            return;
        };
        // SAFETY: 句柄是本窗体的分组框；翻转属性后 `layout()` 会按新状态重排并重画。
        unsafe {
            let next = !is_collapsed(hwnd);
            set_collapsed(hwnd, next);
        }
        self.layout();
    }
}

/// 把分组框换成自绘窗口过程：旧过程存进 `GWLP_USERDATA`，未处理的消息原样转回去。
///
/// # Safety
/// `hwnd` 必须是本线程刚创建的 `BS_GROUPBOX` 子窗口，且此后只由本模块处理绘制。
pub(super) unsafe fn attach(hwnd: HWND) {
    if hwnd.0.is_null() {
        return;
    }
    let old = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, group_proc as *const () as isize);
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, old);
}

/// 分组框窗口过程。
///
/// # Safety
/// 只由系统在本线程消息循环里调用；`GWLP_USERDATA` 里是本窗口创建时的原过程地址。
pub(super) unsafe extern "system" fn group_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        // 底色由 `WM_PAINT` 自己补，交给系统擦会先闪一下系统色
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            super::group_paint::paint(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            if in_title(y, scaled(p::dpi_of(hwnd), TITLE_H)) {
                toggle(hwnd);
            }
            LRESULT(0)
        }
        _ => {
            let old = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
            if old != 0 {
                let proc: WNDPROC = std::mem::transmute(old);
                return CallWindowProcW(proc, hwnd, msg, wparam, lparam);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

/// 把点击转成 `Form::toggle_group`：沿父链找到主窗体指针即可。
///
/// # Safety
/// `hwnd` 是本节的自绘分组框；父链上的窗体由主窗体持有，只在同线程内短借用。
unsafe fn toggle(hwnd: HWND) {
    if GetDlgCtrlID(hwnd) < ID_BASE {
        return;
    }
    let mut cur = hwnd;
    for _ in 0..3 {
        let Ok(parent) = GetParent(cur) else {
            return;
        };
        if parent.0.is_null() {
            return;
        }
        let ptr = GetWindowLongPtrW(parent, GWLP_USERDATA) as *mut Form;
        if !ptr.is_null() {
            if let Some(index) = group_index(GetDlgCtrlID(hwnd)) {
                (*ptr).toggle_group(index);
            }
            return;
        }
        cur = parent;
    }
}
#[cfg(test)]
#[path = "ui_group_tests.rs"]
mod tests;
