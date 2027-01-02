//! 同分区内窗口环形切换（`nextTab` / `prevTab` 热键，对齐上游 `LayoutAssignedWindows::CycleWindows`）：
//! 候选为同分区集合、同显示器且在当前虚拟桌面的窗口，按分区内排序键（`FancyZones_TabSortKeyWithinZone`）排列。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, IsIconic, IsWindow, IsWindowVisible, SetForegroundWindow,
};

use crate::fzcore::{desktop, window_props, window_tabs};

fn same_zones(a: &[usize], b: &[usize]) -> bool {
    a.len() == b.len() && a.iter().all(|zone| b.contains(zone))
}

fn candidates(fg: HWND, assignment: &crate::fzcore::state::Assignment) -> Vec<HWND> {
    let list = crate::fzcore::window_enum::top_level_windows();
    let mut found: Vec<(usize, HWND)> = Vec::new();
    for hwnd in list {
        // SAFETY: `hwnd` 来自本函数刚枚举的顶层窗口，可能已被销毁；三个查询都只返回布尔，
        // 不接管句柄、不解引用窗口内部结构。
        let usable = unsafe {
            IsWindow(Some(hwnd)).as_bool()
                && IsWindowVisible(hwnd).as_bool()
                && !IsIconic(hwnd).as_bool()
        };
        if !usable || !desktop::is_window_on_current(hwnd) {
            continue;
        }
        let same = window_props::assignment(hwnd).is_some_and(|a| {
            a.monitor == assignment.monitor && same_zones(&a.zones, &assignment.zones)
        });
        if same {
            // 排序键缺失（旧窗口 / 未写入）时排到末尾，同键保持枚举顺序
            found.push((window_tabs::get(hwnd).unwrap_or(usize::MAX), hwnd));
        }
    }
    found.sort_by_key(|(key, _)| *key);
    let mut ordered: Vec<HWND> = found.into_iter().map(|(_, hwnd)| hwnd).collect();
    if let Some(pos) = ordered.iter().position(|h| *h == fg) {
        ordered.rotate_left(pos);
    }
    ordered
}

/// 同一分区内切换窗口（`nextTab` / `prevTab` 热键）。
pub fn cycle_windows(reverse: bool) -> bool {
    // SAFETY: 无入参，只读当前前台窗口句柄；返回值为 0 时下面直接返回 false。
    let fg = unsafe { GetForegroundWindow() };
    if fg.0.is_null() {
        return false;
    }
    let Some(assignment) = window_props::assignment(fg) else {
        return false;
    };
    let ordered = candidates(fg, &assignment);
    // 前景窗口必须在候选里（不满足时无从定位相对位置）
    if ordered.first() != Some(&fg) {
        return false;
    }
    let Some(next) = cycle_index(0, ordered.len(), reverse) else {
        return false;
    };
    // SAFETY: `ordered[next]` 由本函数筛过（存活且可见）；`SetForegroundWindow` 只请求切前台，
    // 失败（被前台锁定策略拒绝）时返回 0，这里忽略返回值按已切换处理。
    unsafe {
        let _ = SetForegroundWindow(ordered[next]);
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
