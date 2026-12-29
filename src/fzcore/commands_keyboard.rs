//! 键盘吸附分发（对齐上游 `WindowKeyboardSnap`）：
//! `moveWindowsBasedOnPosition` 开时按位置/Alt 扩展，关时按分区序号循环。

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::extend::extend;
use super::geom;
use super::{snap_to, zones_for};
use crate::fzcore::monitor::{self, MonitorGeom};
use crate::fzcore::settings::Settings;
use crate::fzcore::state;
use crate::fzcore::viewport;
use crate::fzcore::window;
use crate::fzcore::zones::PixelZone;

const VK_LEFT: u32 = 0x25;
const VK_RIGHT: u32 = 0x27;

/// `Win[+Ctrl+Alt/Alt]+方向键` 入口；`alt` 表示和弦包含 Alt（用于扩展多选）。
pub fn snap_by_keyboard(vk: u32, alt: bool) -> bool {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return false;
    }
    let settings = state::with(|s| s.settings.clone());
    if !window::is_processable(hwnd, &settings) {
        return false;
    }
    let Some(monitor) = viewport::for_window(hwnd) else {
        return false;
    };
    if settings.move_windows_based_on_position {
        let window_rect = window::window_rect(hwnd);
        if alt {
            extend(hwnd, &monitor, vk, window_rect)
        } else {
            snap_by_position(hwnd, &monitor, vk, &window_rect, &settings)
        }
    } else if vk == VK_LEFT || vk == VK_RIGHT {
        snap_by_index(hwnd, &monitor, vk, &settings)
    } else {
        false
    }
}

/// 窗口在指定工作区当前占用的分区编号（升序）。
pub(super) fn assigned_zones(hwnd: HWND, monitor_handle: isize) -> Vec<usize> {
    state::with(|s| {
        s.snapped
            .get(&(hwnd.0 as isize))
            .filter(|a| a.monitor == monitor_handle)
            .map(|a| {
                let mut zones = a.zones.clone();
                zones.sort_unstable();
                zones
            })
            .unwrap_or_default()
    })
}

/// 按显示器顺序环回（`OrderMonitors` 口径）。
fn ordered_monitors() -> Vec<MonitorGeom> {
    let monitors = monitor::all();
    let rects: Vec<RECT> = monitors.iter().map(|m| m.work).collect();
    geom::order_monitors(&rects)
        .into_iter()
        .map(|i| monitors[i].clone())
        .collect()
}

/// 按分区序号吸附（`moveWindowsBasedOnPosition` 关）。
fn snap_by_index(hwnd: HWND, monitor: &MonitorGeom, vk: u32, settings: &Settings) -> bool {
    let ordered = ordered_monitors();
    let multi = ordered.len() > 1 && settings.move_window_across_monitors && !viewport::enabled();
    if multi {
        // 多显示器且允许跨屏：沿显示器顺序逐个尝试，不绕回当前显示器
        let Some(start) = ordered.iter().position(|m| m.handle == monitor.handle) else {
            return false;
        };
        for step in 0..ordered.len() {
            let pos = if vk == VK_LEFT {
                (start + ordered.len() - step) % ordered.len()
            } else {
                (start + step) % ordered.len()
            };
            let target = &ordered[pos];
            let (zones, _) = zones_for(target);
            if zones.is_empty() {
                continue;
            }
            if move_by_index(hwnd, target, &zones, vk, false) {
                return true;
            }
        }
        return false;
    }
    // 单显示器或跨屏合成工作区：在当前工作区循环，失败时按 restoreSize 恢复原位置与尺寸
    let (zones, _) = zones_for(monitor);
    if zones.is_empty() {
        return false;
    }
    let moved = move_by_index(hwnd, monitor, &zones, vk, true);
    if !moved && settings.restore_size {
        window::restore_window_rect(hwnd);
    }
    moved
}

fn move_by_index(
    hwnd: HWND,
    monitor: &MonitorGeom,
    zones: &[PixelZone],
    vk: u32,
    cycle: bool,
) -> bool {
    let assigned = assigned_zones(hwnd, monitor.handle);
    let ids: Vec<usize> = zones.iter().map(|z| z.id).collect();
    let Some(pos) = geom::index_target(vk, &assigned, &ids, cycle) else {
        return false;
    };
    snap_to(hwnd, monitor, zones, ids[pos])
}

/// 按位置吸附（`moveWindowsBasedOnPosition` 开）：优先同显示器，跨屏开启时再找其它显示器。
fn snap_by_position(
    hwnd: HWND,
    monitor: &MonitorGeom,
    vk: u32,
    window_rect: &RECT,
    settings: &Settings,
) -> bool {
    super::extend::reset_extend();
    let (zones, _) = zones_for(monitor);
    if zones.is_empty() {
        return false;
    }
    let all = viewport::all();
    if all.len() > 1 && settings.move_window_across_monitors {
        // 先尝试留在当前显示器（不循环）
        if move_by_position(hwnd, monitor, &zones, window_rect, vk, false) {
            return true;
        }
        // 再按位置在其它显示器分区里找目标
        let mut rects: Vec<RECT> = Vec::new();
        let mut owners: Vec<(MonitorGeom, usize)> = Vec::new();
        for m in &all {
            if m.handle == monitor.handle {
                continue;
            }
            let (mz, _) = zones_for(m);
            for z in &mz {
                rects.push(z.rect);
                owners.push((m.clone(), z.id));
            }
        }
        if let Some(pick) = geom::choose_next_zone(vk, window_rect, &rects) {
            let (target, id) = &owners[pick];
            let (tz, _) = zones_for(target);
            return snap_to(hwnd, target, &tz, *id);
        }
        // 所有显示器都走完：把当前显示器分区加回，从另一侧屏外循环重试
        for z in &zones {
            rects.push(z.rect);
            owners.push((monitor.clone(), z.id));
        }
        let works: Vec<RECT> = all.iter().map(|m| m.work).collect();
        if let Some(work) = viewport::union_rects(&works) {
            let anchor = geom::prepare_rect_for_cycling(*window_rect, &work, vk);
            if let Some(pick) = geom::choose_next_zone(vk, &anchor, &rects) {
                let (target, id) = &owners[pick];
                let (tz, _) = zones_for(target);
                return snap_to(hwnd, target, &tz, *id);
            }
        }
        return false;
    }
    move_by_position(hwnd, monitor, &zones, window_rect, vk, true)
}

/// 在单个工作区内按位置找下一个空闲分区；`cycle` 时到边界后从反方向屏外重试。
fn move_by_position(
    hwnd: HWND,
    monitor: &MonitorGeom,
    zones: &[PixelZone],
    window_rect: &RECT,
    vk: u32,
    cycle: bool,
) -> bool {
    let assigned = assigned_zones(hwnd, monitor.handle);
    let free: Vec<&PixelZone> = zones.iter().filter(|z| !assigned.contains(&z.id)).collect();
    let rects: Vec<RECT> = free.iter().map(|z| z.rect).collect();
    if let Some(pick) = geom::choose_next_zone(vk, window_rect, &rects) {
        return snap_to(hwnd, monitor, zones, free[pick].id);
    }
    if cycle {
        let all: Vec<RECT> = zones.iter().map(|z| z.rect).collect();
        let anchor = geom::prepare_rect_for_cycling(*window_rect, &monitor.work, vk);
        if let Some(pick) = geom::choose_next_zone(vk, &anchor, &all) {
            return snap_to(hwnd, monitor, zones, zones[pick].id);
        }
    }
    false
}
