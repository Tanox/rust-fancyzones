//! 同分区内窗口环形切换（`nextTab` / `prevTab` 热键）。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindow, IsIconic, IsWindow, IsWindowVisible, SetForegroundWindow,
    GW_HWNDFIRST, GW_HWNDNEXT,
};

use crate::fzcore::state;

/// 同一分区内切换窗口（`nextTab` / `prevTab` 热键）。
pub fn cycle_windows(reverse: bool) -> bool {
    let fg = unsafe { GetForegroundWindow() };
    if fg.0.is_null() {
        return false;
    }
    let assignment = state::with(|s| s.snapped.get(&(fg.0 as isize)).cloned());
    let Some(assignment) = assignment else {
        return false;
    };
    // 从 Z 序顶部收集同分区可见且未最小化的窗口（含自身），按环形顺序切换
    let mut candidates: Vec<HWND> = Vec::new();
    let mut fg_index = None;
    let mut current = unsafe { GetWindow(fg, GW_HWNDFIRST).ok() };
    while let Some(hwnd) = current {
        let usable = unsafe {
            IsWindow(Some(hwnd)).as_bool()
                && IsWindowVisible(hwnd).as_bool()
                && !IsIconic(hwnd).as_bool()
        };
        if usable {
            let same = state::with(|s| {
                s.snapped
                    .get(&(hwnd.0 as isize))
                    .map(|a| a.monitor == assignment.monitor && a.zones == assignment.zones)
                    .unwrap_or(false)
            });
            if same {
                if hwnd == fg {
                    fg_index = Some(candidates.len());
                }
                candidates.push(hwnd);
            }
        }
        current = unsafe { GetWindow(hwnd, GW_HWNDNEXT).ok() };
    }
    let Some(idx) = fg_index else {
        return false;
    };
    let Some(next) = cycle_index(idx, candidates.len(), reverse) else {
        return false;
    };
    unsafe {
        let _ = SetForegroundWindow(candidates[next]);
    }
    true
}

/// 环形选择下一个候选索引；不足 2 个窗口时返回 `None`。
fn cycle_index(current: usize, len: usize, reverse: bool) -> Option<usize> {
    if len < 2 {
        return None;
    }
    let step = if reverse { len - 1 } else { 1 };
    Some((current + step) % len)
}

#[cfg(test)]
mod tests {
    use super::cycle_index;

    #[test]
    fn cycle_index_wraps_in_both_directions() {
        assert_eq!(cycle_index(0, 3, false), Some(1));
        assert_eq!(cycle_index(2, 3, false), Some(0));
        assert_eq!(cycle_index(0, 3, true), Some(2));
        assert_eq!(cycle_index(1, 3, true), Some(0));
        assert_eq!(cycle_index(0, 1, false), None);
    }
}
