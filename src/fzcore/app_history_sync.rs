//! 虚拟桌面切换对齐（上游 `AppZoneHistory::SyncVirtualDesktops` 的纯 JSON 版本）：
//! 当前桌面还没有历史时，把「上次使用的桌面」下的条目改记为当前桌面（应对重启后桌面 GUID 变化）；
//! 其余既非当前也不在现有桌面列表里的条目视为过期清理。

use serde_json::{json, Value};

use crate::ids::NULL_GUID;
use crate::json_util::text;
use crate::store;

use super::{history_file, load_root};

fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn entry_has_desktop(entry: &Value, desktop: &str) -> bool {
    entry
        .get("history")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| {
                item.get("device")
                    .is_some_and(|d| eq_ignore_case(&text(d.get("virtual-desktop")), desktop))
            })
        })
}

/// 就地同步历史根节点，返回是否有改动。
pub(super) fn sync_in(root: &mut Value, current: &str, last_used: &str, active: &[String]) -> bool {
    let Some(list) = root
        .get_mut("app-zone-history")
        .and_then(Value::as_array_mut)
    else {
        return false;
    };
    let has_current = list.iter().any(|entry| entry_has_desktop(entry, current));
    let replace = !has_current && !last_used.is_empty() && !eq_ignore_case(last_used, current);
    let keep = |stored: &str| {
        eq_ignore_case(stored, current)
            || stored.is_empty()
            || eq_ignore_case(stored, NULL_GUID)
            || active.is_empty()
            || active.iter().any(|id| eq_ignore_case(id, stored))
    };
    let mut dirty = false;
    let mut next_entries = Vec::with_capacity(list.len());
    for entry in list.iter() {
        let Some(items) = entry.get("history").and_then(Value::as_array) else {
            next_entries.push(entry.clone());
            continue;
        };
        let mut next_items = Vec::with_capacity(items.len());
        for item in items {
            let Some(device) = item.get("device") else {
                next_items.push(item.clone());
                continue;
            };
            let stored = text(device.get("virtual-desktop"));
            if replace && eq_ignore_case(&stored, last_used) {
                let mut moved = item.clone();
                moved["device"]["virtual-desktop"] = json!(current);
                next_items.push(moved);
                dirty = true;
            } else if keep(&stored) {
                next_items.push(item.clone());
            } else {
                dirty = true;
            }
        }
        if next_items.is_empty() {
            dirty = true;
            continue;
        }
        let mut kept = entry.clone();
        kept["history"] = Value::Array(next_items);
        next_entries.push(kept);
    }
    if dirty {
        *list = next_entries;
    }
    dirty
}

/// 启动与切换虚拟桌面时调用：对齐并回写 `app-zone-history.json`。
pub fn sync_virtual_desktops(current: &str, last_used: &str, active: &[String]) {
    let mut root = load_root();
    if sync_in(&mut root, current, last_used, active) {
        if let Ok(text) = serde_json::to_string_pretty(&root) {
            let _ = store::write_verified(&history_file(), &text);
        }
    }
}
