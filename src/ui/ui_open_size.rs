//! 设置面板窗口定位与尺寸：默认逻辑尺寸按 DPI 缩放，再按工作区钳制并居中。

use std::ffi::c_void;

use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::metrics::{WINDOW_H, WINDOW_W};

/// 计算设置面板外框的 (x, y, 宽, 高)。放不下时按工作区钳制，面板滚动仍可兜底。
pub(super) fn window_rect(dpi: u32) -> (i32, i32, i32, i32) {
    let scale = crate::draw_util::dpi_scale(dpi);
    let desired_w = (WINDOW_W as f32 * scale).round() as i32;
    let desired_h = (WINDOW_H as f32 * scale).round() as i32;
    let mut work = RECT::default();
    let mut work_x = 0;
    let mut work_y = 0;
    // SAFETY: `GetSystemMetrics` 不接收任何指针，纯查询；失败返回 0 由下面的工作区钳制兜底。
    let mut work_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    // SAFETY: 同上，纵向系统度量。
    let mut work_h = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    // SAFETY: 出参 `work` 是本栈帧的 `RECT`，`SystemParametersInfoW` 只在本调用内写它；
    // 失败（`is_ok()` 为假）时退化为上面两个 `GetSystemMetrics` 的全屏尺寸。
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut _ as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_ok() {
        work_x = work.left;
        work_y = work.top;
        work_w = work.right - work.left;
        work_h = work.bottom - work.top;
    }
    let margin = (16.0 * scale).round() as i32;
    let min_h = (320.0 * scale).round() as i32;
    let width = desired_w.min(work_w);
    let height = desired_h.min((work_h - margin).max(min_h));
    let x = work_x + ((work_w - width) / 2).max(0);
    let y = work_y + ((work_h - height) / 2).max(0);
    (x, y, width, height)
}
