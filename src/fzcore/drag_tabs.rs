//! Chromium 合并标签页检测（对齐上游 `WindowDrag::MoveSizeEnd` 的窗体检定）：
//! 拖拽开始时记录窗口是否为标准窗口、是否无可见属主；
//! 结束时若标准窗口特征消失（标签页被合并回原窗口 / 窗口已销毁）但仍无可见属主，
//! 则视为合并回原窗口并放弃吸附。

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindow, GetWindowLongPtrW, GetWindowRect, IsWindowVisible, GWL_EXSTYLE, GWL_STYLE, GW_OWNER,
    WS_CAPTION, WS_CHILD, WS_EX_TOOLWINDOW, WS_POPUP, WS_THICKFRAME,
};

/// 拖拽开始时的窗口特征快照。
#[derive(Clone, Copy)]
pub(super) struct TabState {
    pub(super) standard: bool,
    pub(super) no_visible_owner: bool,
}

/// 标准窗口样式判定（纯函数）：非弹出、非子窗口、带标题栏与可缩放边框、非工具窗。
pub(super) fn is_standard_style(style: u32, exstyle: u32) -> bool {
    let popup = style & WS_POPUP.0 != 0;
    let child = style & WS_CHILD.0 != 0;
    let caption = style & WS_CAPTION.0 == WS_CAPTION.0;
    let thick = style & WS_THICKFRAME.0 != 0;
    let tool = exstyle & WS_EX_TOOLWINDOW.0 != 0;
    !popup && !child && caption && thick && !tool
}

fn is_standard_window(hwnd: HWND) -> bool {
    // SAFETY: `GetWindowLongPtrW` 只读窗口样式位；窗口已销毁时返回 0，下面的
    // `is_standard_style` 对 0 判为「不是标准窗」。
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let exstyle = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        is_standard_style(style, exstyle)
    }
}

/// 是否有可见属主窗（对齐上游 `HasVisibleOwner`：属主可见且矩形非零）。
fn has_visible_owner(hwnd: HWND) -> bool {
    // SAFETY: `GetWindow` 只查属主句柄、不接管所有权；取不到或为 0 时按「没有可见属主」处理。
    unsafe {
        let Ok(owner) = GetWindow(hwnd, GW_OWNER) else {
            return false;
        };
        if owner.0.is_null() || !IsWindowVisible(owner).as_bool() {
            return false;
        }
        let mut rect = RECT::default();
        if GetWindowRect(owner, &mut rect).is_err() {
            return true;
        }
        rect.top != rect.bottom && rect.left != rect.right
    }
}

/// 拖拽开始时记录窗口特征。
pub(super) fn capture(hwnd: HWND) -> TabState {
    TabState {
        standard: is_standard_window(hwnd),
        no_visible_owner: !has_visible_owner(hwnd),
    }
}

/// 纯判定：开始时是标准窗口且无可见属主，结束时不再标准窗口但仍无可见属主
/// （对齐上游条件 `!isStandardWindow && hasNoVisibleOwner && 开始时 isStandardWindow && hasNoVisibleOwner`）。
pub(super) fn merged_back_state(
    start: &TabState,
    end_standard: bool,
    end_no_visible_owner: bool,
) -> bool {
    !end_standard && end_no_visible_owner && start.standard && start.no_visible_owner
}

/// 结束时判定：Chromium 标签页被合并回原窗口（或窗口已销毁）时返回 `true`，应放弃吸附。
pub(super) fn merged_back(start: &TabState, hwnd: HWND) -> bool {
    merged_back_state(start, is_standard_window(hwnd), !has_visible_owner(hwnd))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_style_requires_caption_frame_and_no_popup() {
        let standard = WS_CAPTION.0 | WS_THICKFRAME.0;
        assert!(is_standard_style(standard, 0));
        assert!(!is_standard_style(standard | WS_POPUP.0, 0));
        assert!(!is_standard_style(standard | WS_CHILD.0, 0));
        assert!(!is_standard_style(WS_THICKFRAME.0, 0));
        assert!(!is_standard_style(standard, WS_EX_TOOLWINDOW.0));
    }

    #[test]
    fn merged_back_only_when_standard_window_loses_its_traits() {
        let start = TabState {
            standard: true,
            no_visible_owner: true,
        };
        assert!(merged_back_state(&start, false, true));
        assert!(!merged_back_state(&start, true, true));
        assert!(!merged_back_state(&start, false, false));
        let popup = TabState {
            standard: false,
            no_visible_owner: true,
        };
        assert!(!merged_back_state(&popup, false, true));
    }
}
