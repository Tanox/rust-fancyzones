//! 探针③（真实窗口）：显示变化后已吸附窗口按 `display_or_work_area_change_move_windows` 重新摆放。
//! 在探针进程内创建测试窗口并写入全局状态的已吸附记录，再调用真实入口 `reapply_snapped`，
//! 核对窗口被移到分区矩形；两个开关各自生效，开关关闭时窗口必须原地不动。

#[path = "probe_window_win.rs"]
mod win;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;

use crate::fzcore::app_reapply::{reapply_snapped, ReapplyReason};
use crate::fzcore::applied::AppliedEntry;
use crate::fzcore::monitor::{self, MonitorGeom};
use crate::fzcore::state::{self, Assignment};
use crate::fzcore::window;
use crate::fzcore::zones;

use super::{probe_layout, ProbeResult};
use win::{at_position, create_test_window, place, show, PROBE_SIZE};

const NAME: &str = "已吸附窗口随显示变化重摆";

/// 用真实窗口走 `reapply_snapped`：两个开关各自生效、显示变化会重排已吸附窗口。
fn run_check(monitor: &MonitorGeom, hwnd: HWND) -> ProbeResult {
    let layout = probe_layout(0, false);
    let zones = zones::zones_for(monitor, &layout);
    let Some(target) = window::union_rect(&zones, &[0]) else {
        return ProbeResult {
            name: NAME,
            ok: false,
            detail: "分区几何为空，无法计算吸附目标".to_string(),
        };
    };
    let entry = AppliedEntry {
        monitor: monitor.monitor.monitor.clone(),
        instance: monitor.monitor.instance.clone(),
        number: monitor.monitor.number,
        serial: String::new(),
        layout: layout.clone(),
    };
    state::with(|s| {
        s.settings.display_or_work_area_change_move_windows = true;
        s.settings.zone_set_change_move_windows = false;
        s.applied = vec![entry];
        s.snapped.insert(
            hwnd.0 as isize,
            Assignment {
                monitor: monitor.handle,
                zones: vec![0],
            },
        );
    });
    // 停在显示器工作区内、但明显偏离分区 0 的初始位置
    let parked = RECT {
        left: monitor.work.left + 8,
        top: monitor.work.top + 8,
        right: monitor.work.left + 8 + PROBE_SIZE.0,
        bottom: monitor.work.top + 8 + PROBE_SIZE.1,
    };
    let mut ok = true;
    let mut detail = String::new();

    // 显示变化开关开：重排到当前几何下分区 0 的左上角
    place(hwnd, parked);
    reapply_snapped(ReapplyReason::DisplayChanged);
    let after_on = window::window_rect(hwnd);
    if !at_position(after_on, target) {
        ok = false;
        detail.push_str(&format!(
            "显示变化开关开时未移到 {}，实际 {}; ",
            show(target),
            show(after_on)
        ));
    }

    // 显示变化开关关：窗口保持原地
    state::with(|s| s.settings.display_or_work_area_change_move_windows = false);
    place(hwnd, parked);
    reapply_snapped(ReapplyReason::DisplayChanged);
    let after_off = window::window_rect(hwnd);
    if !at_position(after_off, parked) {
        ok = false;
        detail.push_str(&format!("显示变化开关关时窗口被移动 {}; ", show(after_off)));
    }

    // 分区集变化开关打开后才重排（两个开关互不代用）
    state::with(|s| s.settings.zone_set_change_move_windows = true);
    reapply_snapped(ReapplyReason::ZoneSetChanged);
    let after_zone = window::window_rect(hwnd);
    if !at_position(after_zone, target) {
        ok = false;
        detail.push_str(&format!(
            "分区集变化开关开时未重排，实际 {}; ",
            show(after_zone)
        ));
    }

    ProbeResult {
        name: NAME,
        ok,
        detail: if detail.is_empty() {
            format!(
                "显示变化开→{}，关→保持 {}，分区集变化开→重排",
                show(target),
                show(parked)
            )
        } else {
            detail
        },
    }
}

/// 探针③的真实窗口检查；没有任何显示器时跳过（返回 `None`）。
pub(super) fn check() -> Option<ProbeResult> {
    let monitor = monitor::all().into_iter().next()?;
    let Some(hwnd) = create_test_window() else {
        return Some(ProbeResult {
            name: NAME,
            ok: false,
            detail: "无法创建测试窗口".to_string(),
        });
    };
    let saved = state::with(|s| (s.settings.clone(), s.applied.clone(), s.snapped.clone()));
    let result = run_check(&monitor, hwnd);
    state::with(|s| {
        s.settings = saved.0;
        s.applied = saved.1;
        s.snapped = saved.2;
    });
    // SAFETY: `hwnd` 由本探针的 `create_test_window` 创建、从未 `DestroyWindow` 过；
    // 系统状态已在上一句还原，此处销毁是最后一次触碰该窗口。
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
    Some(result)
}
