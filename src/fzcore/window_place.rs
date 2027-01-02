//! 窗口放置方案与语义（从 `window_move.rs` 拆出，公开 API 由 `window_move` 重导出）。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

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
pub(super) fn place_window(hwnd: HWND, target: RECT, snap: bool) {
    // SAFETY: `wp.length` 按结构体真实大小写好，`GetWindowPlacement` 只往里写；后续
    // `SetWindowPlacement` / `SetWindowPos` 都用「不抢焦点、不改 Z 序」的标志位，
    // `hwnd` 由调用方保证存活（调用前已按设置筛过窗口）。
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
