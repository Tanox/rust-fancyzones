//! 读取 `editor-parameters.json`（本体拉起编辑器前写入）：取目标显示器名称与工作区尺寸，
//! 供预览按真实宽高比缩放；文件缺失或损坏时回退 1920×1080。

use std::path::Path;

use serde_json::Value;

use crate::json_util::{flag, number, text};
use crate::store;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TargetMonitor {
    pub(crate) label: String,
    pub(crate) work_w: i32,
    pub(crate) work_h: i32,
}

impl Default for TargetMonitor {
    fn default() -> Self {
        Self {
            label: "—".to_string(),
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
        work_w,
        work_h,
    }
}
