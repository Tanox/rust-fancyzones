//! 窗口移动与拖拽外观：DWM 边框修正后的位置设置、吸附、恢复尺寸与透明效果。

use std::ffi::c_void;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::zones::PixelZone;

pub fn window_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut rect);
    }
    rect
}

fn frame_bounds(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut rect = RECT::default();
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rect as *mut RECT as *mut c_void,
            std::mem::size_of::<RECT>() as u32,
        )
        .ok()?;
        if rect.right > rect.left && rect.bottom > rect.top {
            Some(rect)
        } else {
            None
        }
    }
}

/// 把目标分区矩形换算成窗口外框矩形（补偿 DWM 不可见边框；不可缩放窗口保持原尺寸）。
pub fn adjust_rect_for_window(hwnd: HWND, target: RECT) -> RECT {
    let mut out = target;
    let win = window_rect(hwnd);
    if let Some(frame) = frame_bounds(hwnd) {
        out.left -= frame.left - win.left;
        out.right -= frame.right - win.right;
        out.bottom -= frame.bottom - win.bottom;
    }
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        if style & WS_SIZEBOX.0 == 0 {
            out.right = out.left + (win.right - win.left);
            out.bottom = out.top + (win.bottom - win.top);
        }
    }
    out
}

/// 放置方案（纯函数 `plan_placement` 的产物）：`use_placement` 走 `SetWindowPlacement`（最小化 / 最大化
/// 窗口），否则直接 `SetWindowPos`；`de_maximize` 先解除最大化；`re_maximize` 后重新最大化；`hide` 保持隐藏。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacementPlan {
    pub use_placement: bool,
    pub de_maximize: bool,
    pub re_maximize: bool,
    pub hide: bool,
}

/// 放置语义（对齐上游 `WindowUtils::SizeWindowToRect` 的 `maximizeLater` 判定）：`snap` 为真为吸附语义
/// （`snapZone = true`：最大化窗口解除最大化后落在目标矩形）；为假为迁移语义（最大化窗口保持最大化）。
pub fn plan_placement(show_cmd: u32, visible: bool, snap: bool) -> PlacementPlan {
    let minimized = show_cmd == SW_SHOWMINIMIZED.0 as u32;
    let maximized = show_cmd == SW_SHOWMAXIMIZED.0 as u32;
    PlacementPlan {
        use_placement: minimized || maximized,
        de_maximize: maximized,
        re_maximize: !snap && maximized && visible,
        hide: !visible,
    }
}

/// 按放置语义把窗口挪到目标矩形（不激活、不改 Z 序）。
fn place_window(hwnd: HWND, target: RECT, snap: bool) {
    unsafe {
        let mut wp = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        let _ = GetWindowPlacement(hwnd, &mut wp);
        let plan = plan_placement(wp.showCmd, IsWindowVisible(hwnd).as_bool(), snap);
        if !plan.use_placement {
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOCOPYBITS;
            let _ = SetWindowPos(
                hwnd,
                None,
                target.left,
                target.top,
                target.right - target.left,
                target.bottom - target.top,
                flags,
            );
            return;
        }
        wp.showCmd = SW_RESTORE.0 as u32;
        if plan.hide {
            wp.showCmd = SW_HIDE.0 as u32;
        }
        if plan.de_maximize {
            wp.flags &= !WPF_RESTORETOMAXIMIZED;
        }
        wp.rcNormalPosition = target;
        wp.flags |= WPF_ASYNCWINDOWPLACEMENT;
        let _ = SetWindowPlacement(hwnd, &wp);
        if plan.re_maximize {
            // 同步设置新位置后再最大化，避免两次异步放置竞态
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
            let _ = SetWindowPos(
                hwnd,
                None,
                target.left,
                target.top,
                target.right - target.left,
                target.bottom - target.top,
                flags,
            );
            wp.showCmd = SW_SHOWMAXIMIZED.0 as u32;
            wp.flags &= !WPF_ASYNCWINDOWPLACEMENT;
            let _ = SetWindowPlacement(hwnd, &wp);
        }
    }
}

/// 把窗口移动到目标矩形（迁移语义：最大化窗口保持最大化；不激活、不改 Z 序）。
pub fn move_window_to(hwnd: HWND, target: RECT) {
    place_window(hwnd, target, false);
}

/// 把窗口吸附到目标矩形（吸附语义：最大化窗口解除最大化后落在目标矩形）。
pub fn move_window_to_zone(hwnd: HWND, target: RECT) {
    place_window(hwnd, target, true);
}

/// 分区矩形的并集（吸附目标矩形）；无命中分区时返回 `None`。
pub fn union_rect(zones: &[PixelZone], ids: &[usize]) -> Option<RECT> {
    let mut combined: Option<RECT> = None;
    for zone in zones.iter().filter(|z| ids.contains(&z.id)) {
        combined = Some(match combined {
            Some(c) => RECT {
                left: c.left.min(zone.rect.left),
                top: c.top.min(zone.rect.top),
                right: c.right.max(zone.rect.right),
                bottom: c.bottom.max(zone.rect.bottom),
            },
            None => zone.rect,
        });
    }
    combined
}

/// 把窗口吸附到若干分区的并集矩形（吸附语义，不保留最大化）。
pub fn snap_to_zones(hwnd: HWND, zones: &[PixelZone], ids: &[usize]) -> Option<RECT> {
    let rect = union_rect(zones, ids)?;
    let adjusted = adjust_rect_for_window(hwnd, rect);
    move_window_to_zone(hwnd, adjusted);
    Some(adjusted)
}

#[path = "window_state.rs"]
mod window_state;
#[cfg(test)]
use window_state::transparency_map;
pub use window_state::{
    forget_window, has_saved_size, restore_window_rect, restore_window_size, save_window_size,
    set_drag_transparency,
};

#[cfg(test)]
mod placement_tests {
    use super::*;

    #[test]
    fn placement_plan_split_snap_and_migrate_semantics() {
        let max = SW_SHOWMAXIMIZED.0 as u32;
        // 吸附语义：解除最大化后落在目标矩形，不重新最大化
        let snap = plan_placement(max, true, true);
        assert!(snap.use_placement && snap.de_maximize && !snap.re_maximize && !snap.hide);
        // 迁移语义：最大化窗口保持最大化
        let migrate = plan_placement(max, true, false);
        assert!(migrate.use_placement && migrate.de_maximize && migrate.re_maximize);
        // 不可见的最大化窗口不重新最大化（上游 maximizeLater 要求窗口可见）
        let hidden = plan_placement(max, false, false);
        assert!(hidden.hide && !hidden.re_maximize);
        // 普通窗口直接 SetWindowPos；最小化窗口走放置但不解除 / 恢复最大化
        let normal = plan_placement(SW_SHOWNORMAL.0 as u32, true, true);
        assert!(!normal.use_placement && !normal.de_maximize && !normal.re_maximize);
        let minimized = plan_placement(SW_SHOWMINIMIZED.0 as u32, true, true);
        assert!(minimized.use_placement && !minimized.de_maximize);
    }
}

#[cfg(test)]
#[path = "window_move_tests.rs"]
mod tests;
