//! 同分区窗口切换顺序键（对齐上游 `FancyZonesWindowProperties::Get/SetTabSortKeyWithinZone`）：
//! 窗口属性 `FancyZones_TabSortKeyWithinZone` 存 `key + 1`（值为 0 / 缺失表示未设置）。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::UI::WindowsAndMessaging::{GetPropW, RemovePropW, SetPropW};

use crate::platform;

use super::state;

const TAB_SORT_KEY: &str = "FancyZones_TabSortKeyWithinZone";

fn with_prop_name<T>(action: impl FnOnce(PCWSTR) -> T) -> T {
    let wide = platform::wide(TAB_SORT_KEY);
    action(PCWSTR(wide.as_ptr()))
}

/// 读取窗口在分区内的排序键（未写入或值为 0 时返回 `None`）。
pub fn get(hwnd: HWND) -> Option<usize> {
    // SAFETY: `with_prop_name` 把宽串建在本栈帧，`PCWSTR` 只在闭包调用期有效；`GetPropW`
    // 只读该串，返回的是图元值，不解引用。
    let raw = unsafe { with_prop_name(|name| GetPropW(hwnd, name)) }.0 as usize;
    (raw != 0).then_some(raw - 1)
}

/// 写入排序键（`None` 移除属性）。
pub fn set(hwnd: HWND, key: Option<usize>) {
    // SAFETY: 同上，宽串由 `with_prop_name` 在本栈帧持有；`SetPropW` 存的是 `key + 1`
    // 这个整数图元（不是指针），`RemovePropW` 只按名删属性、不释放它。
    unsafe {
        with_prop_name(|name| match key {
            Some(key) => {
                let _ = SetPropW(hwnd, name, Some(HANDLE((key + 1) as *mut c_void)));
            }
            None => {
                let _ = RemovePropW(hwnd, name);
            }
        });
    }
}

fn same_zones(a: &[usize], b: &[usize]) -> bool {
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    x.sort_unstable();
    y.sort_unstable();
    x == y
}

/// 同显示器、同分区集合的已有窗口的最大排序键 + 1（没有则从 0 开始）。
pub(super) fn next_key(hwnd: HWND, monitor: isize, zones: &[usize]) -> usize {
    let raw = hwnd.0 as isize;
    let peers: Vec<isize> = state::with(|s| {
        s.snapped
            .iter()
            .filter(|(key, a)| **key != raw && a.monitor == monitor && same_zones(&a.zones, zones))
            .map(|(key, _)| *key)
            .collect()
    });
    let max = peers
        .into_iter()
        .filter_map(|peer| get(HWND(peer as *mut c_void)))
        .max();
    max.map_or(0, |value| value + 1)
}

#[cfg(test)]
mod tests {
    use super::same_zones;

    #[test]
    fn zones_compare_ignoring_order() {
        assert!(same_zones(&[2, 0, 1], &[0, 1, 2]));
        assert!(!same_zones(&[0, 1], &[0, 2]));
    }
}
