//! 探针②（真实窗口）：显示变化后已吸附窗口按 `display_or_work_area_change_move_windows` 重新摆放。
//! 在探针进程内创建可见测试窗口并写入全局状态的已吸附记录，再调用真实入口 `reapply_snapped`，
//! 核对窗口被移到新几何下的分区矩形；开关关闭时窗口必须原地不动。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use crate::fzcore::app::app_runtime::{reapply_snapped, ReapplyReason};
use crate::fzcore::applied::AppliedEntry;
use crate::fzcore::monitor::{self, MonitorGeom};
use crate::fzcore::state::{self, Assignment};
use crate::fzcore::window;
use crate::fzcore::zones;

use super::{probe_layout, ProbeResult};

const NAME: &str = "已吸附窗口随显示变化重摆";
/// 窗口矩形比较容差（像素）：DWM 边框补偿与舍入允许的偏差。
const TOLERANCE: i32 = 2;

/// 创建探针用可见测试窗口（带标题栏与可缩放边框的普通顶层窗口）。
unsafe fn create_test_window() -> Option<HWND> {
    let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
        return None;
    };
    let class = platform::wide("STATIC");
    let title = platform::wide("FancyZonesProbeWindow");
    CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PCWSTR(class.as_ptr()),
        PCWSTR(title.as_ptr()),
        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        40,
        40,
        400,
        300,
        None,
        None,
        Some(HINSTANCE(instance.0)),
        None,
    )
    .ok()
}

/// 把窗口直接摆到指定屏幕矩形（不激活、不改 Z 序）。
fn place(hwnd: HWND, rect: RECT) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

fn rect_close(a: RECT, b: RECT) -> bool {
    (a.left - b.left).abs() <= TOLERANCE
        && (a.top - b.top).abs() <= TOLERANCE
        && (a.right - b.right).abs() <= TOLERANCE
        && (a.bottom - b.bottom).abs() <= TOLERANCE
}

fn show(rect: RECT) -> String {
    format!(
        "[{},{},{},{}]",
        rect.left, rect.top, rect.right, rect.bottom
    )
}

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
    let expected = window::adjust_rect_for_window(hwnd, target);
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
        right: monitor.work.left + 408,
        bottom: monitor.work.top + 308,
    };
    let mut ok = true;
    let mut detail = String::new();

    // 显示变化开关开：重排到当前几何下分区 0 的吸附矩形
    place(hwnd, parked);
    reapply_snapped(ReapplyReason::DisplayChanged);
    let after_on = window::window_rect(hwnd);
    if !rect_close(after_on, expected) {
        ok = false;
        detail.push_str(&format!(
            "显示变化开关开时未移到 {}，实际 {}; ",
            show(expected),
            show(after_on)
        ));
    }

    // 显示变化开关关：窗口保持原地
    state::with(|s| s.settings.display_or_work_area_change_move_windows = false);
    place(hwnd, parked);
    reapply_snapped(ReapplyReason::DisplayChanged);
    let after_off = window::window_rect(hwnd);
    if !rect_close(after_off, parked) {
        ok = false;
        detail.push_str(&format!("显示变化开关关时窗口被移动 {}; ", show(after_off)));
    }

    // 分区集变化开关打开后才重排（两个开关互不代用）
    state::with(|s| s.settings.zone_set_change_move_windows = true);
    reapply_snapped(ReapplyReason::ZoneSetChanged);
    let after_zone = window::window_rect(hwnd);
    if !rect_close(after_zone, expected) {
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
                show(expected),
                show(parked)
            )
        } else {
            detail
        },
    }
}

/// 探针②的真实窗口检查；没有任何显示器时跳过（返回 `None`）。
pub(super) fn check() -> Option<ProbeResult> {
    let monitor = monitor::all().into_iter().next()?;
    let Some(hwnd) = (unsafe { create_test_window() }) else {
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
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
    Some(result)
}
