//! Windows 侧布局套用入口：把已保存的 applied-layouts 身份信息（serial-number、
//! virtual-desktop）补进当前枚举到的显示器，并解析命令行目标后写入配置。

use crate::ids::NULL_GUID;
use crate::json_util::{read_array, text};
use crate::layouts;
use crate::monitors::{self, Monitor};

/// 当前显示器列表；若 applied-layouts.json 里有同设备的旧条目，沿用它的
/// serial-number / virtual-desktop，避免每次切换把这两项丢掉。
pub fn current_monitors() -> Vec<Monitor> {
    let entries = read_array("applied-layouts.json", "applied-layouts");
    let mut monitors = monitors::monitors();
    for monitor in &mut monitors {
        let mut exact: Option<&serde_json::Value> = None;
        let mut same_number: Option<&serde_json::Value> = None;
        for entry in &entries {
            let Some(device) = entry.get("device") else {
                continue;
            };
            if text(device.get("monitor")) != monitor.monitor {
                continue;
            }
            let instance = text(device.get("monitor-instance"));
            if !instance.is_empty() && instance == monitor.instance {
                exact = Some(device);
                break;
            }
            let number = device
                .get("monitor-number")
                .and_then(crate::store::value_to_int)
                .unwrap_or(0);
            if number == monitor.number && same_number.is_none() {
                same_number = Some(device);
            }
        }
        let matched = exact.or(same_number);
        if let Some(device) = matched {
            let serial = text(device.get("serial-number"));
            if !serial.is_empty() {
                monitor.serial = serial;
            }
            let vd = text(device.get("virtual-desktop"));
            monitor.virtual_desktop = if vd.is_empty() {
                NULL_GUID.to_string()
            } else {
                vd
            };
        }
    }
    monitors
}

/// 命令行 `--apply-layout <布局名或uuid> <显示器序号或实例>` 的解析与执行。
pub fn apply_from_cli(layout_sel: &str, monitor_sel: &str) -> Result<String, String> {
    let views = layouts::list_views();
    let layout = views
        .iter()
        .find(|l| l.uuid.eq_ignore_ascii_case(layout_sel))
        .or_else(|| views.iter().find(|l| l.name == layout_sel))
        .or_else(|| {
            views
                .iter()
                .find(|l| l.name == format!("{layout_sel}（自定义）"))
        })
        .or_else(|| {
            let hits: Vec<_> = views
                .iter()
                .filter(|l| l.name.contains(layout_sel))
                .collect();
            if hits.len() == 1 {
                Some(hits[0])
            } else {
                None
            }
        })
        .ok_or_else(|| format!("找不到布局：{layout_sel}"))?;

    let monitors = current_monitors();
    let monitor = resolve_monitor(&monitors, monitor_sel)
        .ok_or_else(|| format!("找不到显示器：{monitor_sel}（用 --monitors 查看序号）"))?;
    crate::applied::apply_layout(layout, monitor)
}

fn resolve_monitor<'a>(monitors: &'a [Monitor], selector: &str) -> Option<&'a Monitor> {
    let selector = selector.trim();
    if let Some(rest) = selector.strip_prefix('#') {
        let number = rest.parse::<i32>().ok()?;
        let hits: Vec<_> = monitors.iter().filter(|m| m.number == number).collect();
        return if hits.len() == 1 { Some(hits[0]) } else { None };
    }
    if let Ok(index) = selector.parse::<usize>() {
        if index >= 1 && index <= monitors.len() {
            return Some(&monitors[index - 1]);
        }
    }
    if let Some(m) = monitors
        .iter()
        .find(|m| m.instance == selector || m.identity() == selector)
    {
        return Some(m);
    }
    let hits: Vec<_> = monitors.iter().filter(|m| m.monitor == selector).collect();
    if hits.len() == 1 {
        Some(hits[0])
    } else {
        None
    }
}
