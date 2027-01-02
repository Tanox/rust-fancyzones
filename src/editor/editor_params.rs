//! 读取 `editor-parameters.json`（本体拉起编辑器前写入）：取目标显示器名称、序号与工作区尺寸，
//! 供预览按真实宽高比缩放、卡片缩略图按工作区比例排布；文件缺失或损坏时回退 1920×1080。
//! 目标显示器到真实显示器的匹配见 `match_monitor` / `find_monitor`。

use std::path::Path;

use serde_json::Value;

use crate::json_util::{flag, number, text};
use crate::monitors::Monitor;
use crate::store;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TargetMonitor {
    /// 界面展示用（`名称 #序号（宽×高）`）。
    pub(crate) label: String,
    /// 设备名（`\\.\DISPLAY1` 等），用于套用布局时匹配显示器；空串表示尚未写入参数。
    pub(crate) name: String,
    /// 显示器序号（同型号多台时与设备名一起定唯一）。
    pub(crate) number: i32,
    pub(crate) work_w: i32,
    pub(crate) work_h: i32,
}

impl Default for TargetMonitor {
    fn default() -> Self {
        Self {
            label: "—".to_string(),
            name: String::new(),
            number: 0,
            work_w: 1920,
            work_h: 1080,
        }
    }
}

pub(crate) fn load_target() -> TargetMonitor {
    load_target_in(&store::config_dir())
}

pub(crate) fn load_target_in(dir: &Path) -> TargetMonitor {
    let Ok(raw) = std::fs::read_to_string(dir.join("editor-parameters.json")) else {
        return TargetMonitor::default();
    };
    let Ok(root) = serde_json::from_str::<Value>(&raw) else {
        return TargetMonitor::default();
    };
    let Some(list) = root.get("monitors").and_then(|v| v.as_array()) else {
        return TargetMonitor::default();
    };
    let picked = list
        .iter()
        .find(|m| flag(m.get("is-selected"), false))
        .or_else(|| list.first());
    let Some(monitor) = picked else {
        return TargetMonitor::default();
    };
    let work_w = number(monitor.get("work-area-width"), 0);
    let work_h = number(monitor.get("work-area-height"), 0);
    if work_w <= 0 || work_h <= 0 {
        return TargetMonitor::default();
    }
    let name = match text(monitor.get("monitor")) {
        n if n.is_empty() => "?".to_string(),
        n => n,
    };
    let number = number(monitor.get("monitor-number"), 0);
    TargetMonitor {
        label: format!("{name} #{number}（{work_w}×{work_h}）"),
        name,
        number,
        work_w,
        work_h,
    }
}

/// 目标显示器 → 真实显示器：先按「设备名 + 序号」精确匹配，再退化为只按设备名（显示器重排过序号）。
pub(crate) fn match_monitor(target: &TargetMonitor, list: &[Monitor]) -> Option<Monitor> {
    if target.name.is_empty() || target.name == "?" {
        return None;
    }
    let same = |m: &Monitor| m.monitor.eq_ignore_ascii_case(&target.name);
    list.iter()
        .find(|m| same(m) && m.number == target.number)
        .or_else(|| list.iter().find(|m| same(m)))
        .cloned()
}

/// 按当前桌面枚举结果解析目标显示器（找不到即无法套用）。
pub(crate) fn find_monitor(target: &TargetMonitor) -> Option<Monitor> {
    match_monitor(target, &crate::layout_apply::current_monitors())
}

#[cfg(test)]
#[path = "editor_params_tests.rs"]
mod tests;
