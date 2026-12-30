//! 拖拽时滚轮切换布局：候选列表（对齐上游 `WheelCycleLayoutIds`）、
//! 下一个布局选择（`PickNextLayoutId`）与切换执行（`SwitchLayout`）。

use crate::applied::apply_layout;
use crate::fzcore::applied::find_for_monitor;
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::{layout_label, state, viewport, window};
use crate::layouts;

/// 滚轮循环候选：有快速切换热键的自定义布局（按热键 0–9 顺序）；
/// 少于 2 个时退回全部自定义布局（编辑器顺序）。
pub(super) fn cycle_ids(hotkeys: &[(i32, String)], custom_ids: Vec<String>) -> Vec<String> {
    let mut sorted = hotkeys.to_vec();
    sorted.sort_by_key(|(key, _)| *key);
    let mut ids: Vec<String> = sorted
        .into_iter()
        .map(|(_, uuid)| uuid)
        .filter(|uuid| custom_ids.iter().any(|c| c.eq_ignore_ascii_case(uuid)))
        .collect();
    dedupe(&mut ids);
    if ids.len() < 2 {
        ids = custom_ids;
        dedupe(&mut ids);
    }
    ids
}

fn dedupe(ids: &mut Vec<String>) {
    let mut seen: Vec<String> = Vec::new();
    ids.retain(|id| {
        let key = id.to_ascii_lowercase();
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
}

/// 当前生效布局 → 下一个（`reverse` 时后退并回绕）；当前不在列表时取尾/首。
pub(super) fn pick_next(ids: &[String], current: Option<&str>, reverse: bool) -> Option<String> {
    let size = ids.len();
    if size < 2 {
        return None;
    }
    let mut next = if reverse { size - 1 } else { 0 };
    if let Some(cur) = current {
        if let Some(i) = ids.iter().position(|id| id.eq_ignore_ascii_case(cur)) {
            next = (i + if reverse { size - 1 } else { 1 }) % size;
        }
    }
    Some(ids[next].clone())
}

/// 当前状态下的滚轮候选列表（热键来自内存状态，自定义布局来自配置文件）。
pub(super) fn current_cycle_ids() -> Vec<String> {
    let hotkeys = state::with(|s| s.layout_hotkeys.clone());
    cycle_ids(&hotkeys, layouts::custom_layout_ids())
}

/// 执行一次滚轮布局切换：光标所在显示器套用下一个候选布局，拖拽中重算高亮，显示布局名标签。
pub(super) fn switch_layout(reverse: bool) {
    let cursor = window::cursor_pos();
    let Some(monitor) = viewport::for_point(cursor) else {
        return;
    };
    let ids = {
        let guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
        let Some(session) = guard.as_ref() else {
            return;
        };
        if !session.snapping || !session.settings.mouse_wheel_layout_switch {
            return;
        }
        session.cycle_ids.clone()
    };
    let current = state::with(|s| {
        let layout = find_for_monitor(&s.applied, &monitor);
        if layout.uuid.is_empty() {
            None
        } else {
            Some(layout.uuid.clone())
        }
    });
    let Some(next_uuid) = pick_next(&ids, current.as_deref(), reverse) else {
        return;
    };
    let Some(view) = layouts::list_views()
        .into_iter()
        .find(|v| v.uuid.eq_ignore_ascii_case(&next_uuid))
    else {
        return;
    };
    if apply_layout(&view, &monitor.monitor).is_err() {
        return;
    }
    state::reload_applied();
    // 拖拽中：按新布局重算当前显示器分区，并强制重画高亮
    refresh_after_switch(&monitor);
    super::drag_move::refresh();
    // 对齐上游 SwitchLayout：切换后显示布局名标签（拖拽中不闪现分区）
    let settings = state::with(|s| s.settings.clone());
    layout_label::show(&view.name, &monitor, &settings);
}

/// 布局切换后同步拖拽会话：按新布局重算当前显示器分区，并清空初始高亮（下次移动重新计算）。
/// 滚轮切换与键盘快速切换布局共用（对齐上游 `SwitchLayout` 的 `MoveSizeUpdate`）。
pub(crate) fn refresh_after_switch(monitor: &MonitorGeom) {
    let mut guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(session) = guard.as_mut() {
        let (zones, sensitivity) = super::drag_snap::zones_for(monitor);
        session.zones = zones;
        session.sensitivity = sensitivity;
        session.initial_highlight.clear();
    }
}

#[cfg(test)]
#[path = "drag_wheel_tests.rs"]
mod tests;
