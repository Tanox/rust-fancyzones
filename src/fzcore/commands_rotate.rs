//! 显示器旋转模式（对齐上游 `FancyZones::RotateWindowsAcrossMonitors`）：
//! 把全部可处理窗口按工作区比例映射到相邻显示器，左方向键逆时针、右方向键顺时针。

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

use super::monitor::{self, MonitorGeom};
use super::state;
use super::window;

/// 按上游 `OrderMonitors` 拓扑排序：显示器 i 阻塞 j 当且仅当
/// `top_i < bottom_j && left_i < right_j`（i≠j）；每轮在未阻塞者中取 `(top, left)` 最小者。
pub(super) fn order_monitors(list: Vec<MonitorGeom>) -> Vec<MonitorGeom> {
    let n = list.len();
    if n < 2 {
        return list;
    }
    let mut blocking = vec![vec![false; n]; n];
    let mut count = vec![0usize; n];
    for i in 0..n {
        for j in 0..n {
            if i != j
                && list[i].work.top < list[j].work.bottom
                && list[i].work.left < list[j].work.right
            {
                blocking[i][j] = true;
                count[j] += 1;
            }
        }
    }
    let mut used = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for _ in 0..n {
        let has_free = (0..n).any(|i| !used[i] && count[i] == 0);
        let mut pick: Option<usize> = None;
        for i in 0..n {
            if used[i] || (has_free && count[i] != 0) {
                continue;
            }
            let better = match pick {
                None => true,
                Some(cur) => {
                    (list[i].work.top, list[i].work.left)
                        < (list[cur].work.top, list[cur].work.left)
                }
            };
            if better {
                pick = Some(i);
            }
        }
        let Some(pick) = pick else { break };
        used[pick] = true;
        for j in 0..n {
            if blocking[pick][j] {
                count[j] = count[j].saturating_sub(1);
            }
        }
        order.push(list[pick].clone());
    }
    order
}

/// 与 Windows `MulDiv` 一致的整数乘除（四舍五入到最近整数）。
fn mul_div(value: i64, mul: i64, den: i64) -> i64 {
    if den == 0 {
        return 0;
    }
    let num = value * mul;
    let d = den.abs();
    let q = (num.abs() + d / 2) / d;
    if num < 0 {
        -q
    } else {
        q
    }
}

fn scale_coordinate(value: i32, src_start: i32, src_size: i32, dst_start: i32, dst_size: i32) -> i32 {
    if src_size == 0 {
        return dst_start;
    }
    let delta = mul_div((value - src_start) as i64, dst_size as i64, src_size as i64) as i32;
    dst_start + delta
}

/// 源显示器工作区内的矩形 → 目标显示器工作区内的按比例映射矩形。
pub(super) fn map_rect(rect: &RECT, src: &RECT, dst: &RECT) -> RECT {
    let (sw, sh) = (src.right - src.left, src.bottom - src.top);
    let (dw, dh) = (dst.right - dst.left, dst.bottom - dst.top);
    RECT {
        left: scale_coordinate(rect.left, src.left, sw, dst.left, dw),
        top: scale_coordinate(rect.top, src.top, sh, dst.top, dh),
        right: scale_coordinate(rect.right, src.left, sw, dst.left, dw),
        bottom: scale_coordinate(rect.bottom, src.top, sh, dst.top, dh),
    }
}

/// 目标显示器索引：逆时针退回上一个（0 回到末尾），顺时针前进到下一个（末尾回到 0）。
pub(super) fn rotated_index(source: usize, count: usize, reverse: bool) -> usize {
    if reverse {
        if source == 0 {
            count - 1
        } else {
            source - 1
        }
    } else {
        (source + 1) % count
    }
}

unsafe extern "system" fn collect(hwnd: HWND, param: LPARAM) -> BOOL {
    let list = &mut *(param.0 as *mut Vec<HWND>);
    list.push(hwnd);
    BOOL(1)
}

fn top_level_windows() -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

/// 把全部可处理窗口移到相邻显示器工作区，返回实际移动的窗口数。
pub fn rotate_windows_across_monitors(reverse: bool) -> usize {
    let monitors = order_monitors(monitor::all());
    if monitors.len() < 2 {
        return 0;
    }
    let settings = state::with(|s| s.settings.clone());
    let mut moved = 0;
    for hwnd in top_level_windows() {
        if !window::is_processable(hwnd, &settings) {
            continue;
        }
        let rect = window::window_rect(hwnd);
        if rect.right <= rect.left || rect.bottom <= rect.top {
            continue;
        }
        let Some(source) = monitor::of_window(hwnd) else {
            continue;
        };
        let Some(source_index) = monitors.iter().position(|m| m.handle == source.handle) else {
            continue;
        };
        let target = &monitors[rotated_index(source_index, monitors.len(), reverse)];
        let mapped = map_rect(&rect, &monitors[source_index].work, &target.work);
        // 先解除原吸附记录，再把窗口移到目标显示器
        state::with(|s| {
            s.snapped.remove(&(hwnd.0 as isize));
        });
        window::move_window_to(hwnd, mapped);
        moved += 1;
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitors::Monitor;

    fn monitor(handle: isize, work: RECT) -> MonitorGeom {
        MonitorGeom {
            handle,
            monitor: Monitor {
                monitor: format!("M{handle}"),
                instance: String::new(),
                number: handle as u32,
                serial: String::new(),
                virtual_desktop: String::new(),
                device_name: format!("M{handle}"),
                width: work.right - work.left,
                height: work.bottom - work.top,
                primary: handle == 1,
            },
            work,
            dpi: 96,
        }
    }

    #[test]
    fn order_monitors_prefers_top_left_and_row_order() {
        let rect = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        // 主屏 (0,0)-(1920,1080)、右侧副屏、下方副屏
        let right = monitor(2, rect(1920, 0, 3840, 1080));
        let main = monitor(1, rect(0, 0, 1920, 1080));
        let below = monitor(3, rect(0, 1080, 1920, 2160));
        let order = order_monitors(vec![below, right, main]);
        let handles: Vec<isize> = order.iter().map(|m| m.handle).collect();
        assert_eq!(handles, vec![1, 2, 3]);
    }

    #[test]
    fn map_rect_scales_proportionally_between_work_areas() {
        let src = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let dst = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };
        let half = RECT { left: 0, top: 0, right: 960, bottom: 540 };
        let mapped = map_rect(&half, &src, &dst);
        assert_eq!(mapped, RECT { left: 1920, top: 0, right: 2880, bottom: 540 });
        // 分辨率不同（含四舍五入）与负坐标原点
        let small = RECT { left: 0, top: 0, right: 1600, bottom: 900 };
        let window = RECT { left: 800, top: 450, right: 1600, bottom: 900 };
        let dst2 = RECT { left: -1280, top: 0, right: 0, bottom: 720 };
        let out = map_rect(&window, &small, &dst2);
        assert_eq!(out, RECT { left: -640, top: 360, right: 0, bottom: 720 });
    }

    #[test]
    fn rotated_index_wraps_around() {
        assert_eq!(rotated_index(0, 3, false), 1);
        assert_eq!(rotated_index(2, 3, false), 0);
        assert_eq!(rotated_index(0, 3, true), 2);
        assert_eq!(rotated_index(1, 3, true), 0);
    }
}
