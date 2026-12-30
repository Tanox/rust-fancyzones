//! 旋转预览的显示器内容编号：按显示器顺序分配（优先设备编号，缺失回退顺序号），
//! 每次提交轮转后编号随内容一起轮转（对齐上游 `EnsureMonitorRotationContentNumbers` /
//! `RotateMonitorRotationContentNumbers`）。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use super::monitor::MonitorGeom;
use super::rotation_numbers::rotate_numbers;

static NUMBERS: OnceLock<Mutex<HashMap<isize, usize>>> = OnceLock::new();

fn cell() -> &'static Mutex<HashMap<isize, usize>> {
    NUMBERS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 纯计算：已有编号覆盖全部显示器且数量一致时沿用，否则按顺序重建
/// （设备编号 > 0 用设备编号，否则回退顺序号 `i + 1`，对齐上游 `GetMonitorDisplayNumber` 的回退）。
pub(super) fn assign_numbers(
    existing: &HashMap<isize, usize>,
    monitors: &[(isize, usize)],
) -> HashMap<isize, usize> {
    let covered = existing.len() == monitors.len()
        && monitors
            .iter()
            .all(|(handle, _)| existing.contains_key(handle));
    if covered {
        return existing.clone();
    }
    monitors
        .iter()
        .enumerate()
        .map(|(i, (handle, device))| (*handle, if *device > 0 { *device } else { i + 1 }))
        .collect()
}

/// 保证每块显示器都有内容编号（显示器数量或身份变化时重建）。
pub(super) fn ensure(monitors: &[MonitorGeom]) {
    let list: Vec<(isize, usize)> = monitors
        .iter()
        .map(|m| (m.handle, m.monitor.number.max(0) as usize))
        .collect();
    let mut map = cell().lock().unwrap_or_else(|e| e.into_inner());
    let next = assign_numbers(&map, &list);
    *map = next;
}

/// 取显示器当前内容编号（缺失时回退 `fallback`）。
pub(super) fn number_of(handle: isize, fallback: usize) -> usize {
    let map = cell().lock().unwrap_or_else(|e| e.into_inner());
    map.get(&handle).copied().unwrap_or(fallback)
}

/// 提交轮转后把内容编号随窗口一起挪到目标显示器。
pub(super) fn rotate(monitors: &[MonitorGeom], reverse: bool) {
    if monitors.is_empty() {
        return;
    }
    let handles: Vec<isize> = monitors.iter().map(|m| m.handle).collect();
    let mut map = cell().lock().unwrap_or_else(|e| e.into_inner());
    let numbers: Vec<usize> = handles
        .iter()
        .enumerate()
        .map(|(i, h)| map.get(h).copied().unwrap_or(i + 1))
        .collect();
    let rotated = rotate_numbers(&numbers, reverse);
    for (h, n) in handles.iter().zip(rotated) {
        map.insert(*h, n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_keeps_existing_when_all_monitors_covered() {
        let existing = HashMap::from([(1isize, 2usize), (2, 1)]);
        let same = assign_numbers(&existing, &[(1, 3), (2, 4)]);
        assert_eq!(same, existing);
    }

    #[test]
    fn assign_rebuilds_on_new_monitor_and_falls_back_to_order() {
        let existing = HashMap::from([(1isize, 2usize)]);
        let next = assign_numbers(&existing, &[(1, 0), (5, 4)]);
        assert_eq!(next.get(&1), Some(&1));
        assert_eq!(next.get(&5), Some(&4));
    }
}
