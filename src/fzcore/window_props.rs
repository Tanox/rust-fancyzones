//! 已吸附窗口的自身属性（对齐上游 `FancyZonesWindowProperties`）：
//! 分区索引集合以 64 位位掩码写进窗口属性（`FancyZones_zones` + `FancyZones_zones_max128`），
//! 本体重启或进程内吸附记录丢失后仍可从窗口读回。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::UI::WindowsAndMessaging::{GetPropW, RemovePropW, SetPropW};

use crate::platform;

use super::state::{self, Assignment};
use super::viewport;

const ZONES_64: &str = "FancyZones_zones";
const ZONES_128: &str = "FancyZones_zones_max128";

/// 分区索引集合 → 两段 64 位位掩码（0–63 放 `part1`，64–127 放 `part2`）。
pub(super) fn encode(zones: &[usize]) -> (u64, u64) {
    let mut part1 = 0u64;
    let mut part2 = 0u64;
    for &zone in zones {
        if zone <= 63 {
            part1 |= 1u64 << zone;
        } else if zone < 128 {
            part2 |= 1u64 << (zone - 64);
        }
    }
    (part1, part2)
}

/// 两段位掩码 → 升序分区索引集合。
pub(super) fn decode(part1: u64, part2: u64) -> Vec<usize> {
    let mut zones = Vec::new();
    for bit in 0..64u32 {
        if part1 & (1u64 << bit) != 0 {
            zones.push(bit as usize);
        }
    }
    for bit in 0..64u32 {
        if part2 & (1u64 << bit) != 0 {
            zones.push(bit as usize + 64);
        }
    }
    zones
}

fn with_prop_name<T>(name: &str, action: impl FnOnce(PCWSTR) -> T) -> T {
    let wide = platform::wide(name);
    action(PCWSTR(wide.as_ptr()))
}

/// 把分区集合写入窗口属性（先清旧值；空集合等同清除）。
pub fn stamp_zones(hwnd: HWND, zones: &[usize]) {
    remove_zones(hwnd);
    let (part1, part2) = encode(zones);
    // SAFETY: `with_prop_name` 把宽串建在本栈帧，`PCWSTR` 只在闭包调用期有效；`SetPropW`
    // 存的是 64 位位掩码这个整数图元（不是指针），窗口销毁时由系统丢弃属性。
    unsafe {
        if part1 != 0 {
            with_prop_name(ZONES_64, |name| {
                let _ = SetPropW(hwnd, name, Some(HANDLE(part1 as *mut c_void)));
            });
        }
        if part2 != 0 {
            with_prop_name(ZONES_128, |name| {
                let _ = SetPropW(hwnd, name, Some(HANDLE(part2 as *mut c_void)));
            });
        }
    }
}

/// 读取窗口属性里的分区集合（未写入或只写了零掩码时为空）。
pub fn retrieve_zones(hwnd: HWND) -> Vec<usize> {
    // SAFETY: 同上，宽串由 `with_prop_name` 在本栈帧持有；`GetPropW` 只读该串并返回图元值，
    // 转成 `u64` 位掩码后不再解引用。
    unsafe {
        let part1 = with_prop_name(ZONES_64, |name| GetPropW(hwnd, name)).0 as usize as u64;
        let part2 = with_prop_name(ZONES_128, |name| GetPropW(hwnd, name)).0 as usize as u64;
        decode(part1, part2)
    }
}

/// 移除窗口上的分区属性。
pub fn remove_zones(hwnd: HWND) {
    // SAFETY: `RemovePropW` 只按名删属性、不释放存进去的整数图元；宽串由 `with_prop_name` 持有。
    unsafe {
        with_prop_name(ZONES_64, |name| {
            let _ = RemovePropW(hwnd, name);
        });
        with_prop_name(ZONES_128, |name| {
            let _ = RemovePropW(hwnd, name);
        });
    }
}

/// 吸附到若干分区：写入分区属性与分区内排序键，并更新进程内吸附记录。
pub fn assign(hwnd: HWND, monitor: isize, zones: &[usize]) {
    stamp_zones(hwnd, zones);
    let key = super::window_tabs::next_key(hwnd, monitor, zones);
    super::window_tabs::set(hwnd, Some(key));
    state::with(|s| {
        s.snapped.insert(
            hwnd.0 as isize,
            Assignment {
                monitor,
                zones: zones.to_vec(),
            },
        );
    });
}

/// 解除吸附：同时清掉进程内记录、分区属性与分区内排序键。
pub fn clear(hwnd: HWND) {
    state::with(|s| {
        s.snapped.remove(&(hwnd.0 as isize));
    });
    remove_zones(hwnd);
    super::window_tabs::set(hwnd, None);
}

/// 取窗口当前吸附记录：优先进程内状态，缺失时从窗口属性恢复并回填状态。
pub fn assignment(hwnd: HWND) -> Option<Assignment> {
    let raw = hwnd.0 as isize;
    if let Some(found) = state::with(|s| s.snapped.get(&raw).cloned()) {
        return Some(found);
    }
    restore(hwnd)
}

fn restore(hwnd: HWND) -> Option<Assignment> {
    let zones = retrieve_zones(hwnd);
    if zones.is_empty() {
        return None;
    }
    let raw = hwnd.0 as isize;
    let monitor = viewport::for_window(hwnd)?.handle;
    let assignment = Assignment { monitor, zones };
    state::with(|s| {
        s.snapped.entry(raw).or_insert_with(|| assignment.clone());
    });
    Some(assignment)
}

/// 启动时扫描顶层窗口，按窗口属性恢复已吸附记录（重排、同分区切换等继续生效）。
pub fn hydrate() {
    for hwnd in super::window_enum::top_level_windows() {
        let _ = restore(hwnd);
    }
}

#[cfg(test)]
#[path = "window_props_tests.rs"]
mod tests;
