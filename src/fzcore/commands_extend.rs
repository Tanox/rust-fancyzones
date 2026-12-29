//! `Win+Alt+方向键` 扩展多选（对齐上游 `WindowKeyboardSnap::Extend`）：
//! 从当前分区或窗口位置按方向选取相邻空闲分区，连续按键时从上一次落点继续扩展。

use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HWND, RECT};

use super::geom;
use super::{snap_to_zones, zones_for};
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::zones::{self, PixelZone};

struct ExtendData {
    hwnd: isize,
    final_zone: usize,
    initial: Vec<usize>,
}

static EXTEND: OnceLock<Mutex<Option<ExtendData>>> = OnceLock::new();

fn cell() -> &'static Mutex<Option<ExtendData>> {
    EXTEND.get_or_init(|| Mutex::new(None))
}

/// 普通键盘吸附会清空扩展状态（对齐上游 `m_extendData.Reset()`）。
pub(super) fn reset_extend() {
    *cell().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// 扩展多选入口：`monitor` 为窗口所在生效视口。
pub(super) fn extend(hwnd: HWND, monitor: &MonitorGeom, vk: u32, window_rect: RECT) -> bool {
    let (zones, _) = zones_for(monitor);
    if zones.is_empty() {
        return false;
    }
    let raw = hwnd.0 as isize;
    let applied = super::keyboard::assigned_zones(hwnd, monitor.handle);
    // 已扩展过：只排除上一次的目标分区，并从该分区矩形继续；
    // 否则排除窗口当前占用的分区，从窗口实际位置开始。
    let (anchor, used): (RECT, Vec<usize>) = {
        let guard = cell().lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref().filter(|d| d.hwnd == raw) {
            Some(d) => match zones.iter().find(|z| z.id == d.final_zone) {
                Some(zone) => (zone.rect, vec![d.final_zone]),
                None => (window_rect, applied.clone()),
            },
            None => (window_rect, applied.clone()),
        }
    };
    let free: Vec<&PixelZone> = zones.iter().filter(|z| !used.contains(&z.id)).collect();
    let rects: Vec<RECT> = free.iter().map(|z| z.rect).collect();
    let Some(pick) = geom::choose_next_zone(vk, &anchor, &rects) else {
        return false;
    };
    let target = free[pick].id;
    let selected = {
        let mut guard = cell().lock().unwrap_or_else(|e| e.into_inner());
        let extended = matches!(guard.as_ref(), Some(d) if d.hwnd == raw);
        let (initial, selected) = if extended {
            let Some(data) = guard.as_mut() else {
                return false;
            };
            let selected = zones::combined_zone_range(&zones, &data.initial, &[target]);
            data.final_zone = target;
            (data.initial.clone(), selected)
        } else if applied.is_empty() {
            // 未吸附的窗口：以目标分区作为起点
            (vec![target], vec![target])
        } else {
            let selected = zones::combined_zone_range(&zones, &applied, &[target]);
            (applied.clone(), selected)
        };
        *guard = Some(ExtendData {
            hwnd: raw,
            final_zone: target,
            initial,
        });
        selected
    };
    snap_to_zones(hwnd, monitor, &zones, &selected)
}
