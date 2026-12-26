//! 写入 applied-layouts.json：改动前备份 `.bak`、临时文件覆盖写入触发本体热加载、
//! 写后回读校验，校验或解析失败时从备份恢复。

use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;

use crate::applied_io::{applied_file, backup_file, load_or_restore, parse_root};
use crate::ids::NULL_GUID;
use crate::json_util::{number, text};
use crate::layouts::LayoutView;
use crate::monitors::Monitor;
use crate::store;

/// 与本体 `FancyZonesDataTypes::operator==(DeviceId, DeviceId)` 一致：
/// monitor 必须相同；instance 不同时退回比较 monitor-number。
fn device_matches(device: &Value, monitor: &Monitor) -> bool {
    let id = text(device.get("monitor"));
    if id != monitor.monitor {
        return false;
    }
    let instance = text(device.get("monitor-instance"));
    if instance != monitor.instance {
        number(device.get("monitor-number"), 0) == monitor.number
    } else {
        true
    }
}

fn build_entry(existing: Option<&Value>, layout: &LayoutView, monitor: &Monitor) -> Value {
    let mut device = match existing {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    device.insert("monitor".into(), Value::String(monitor.monitor.clone()));
    device.insert(
        "monitor-instance".into(),
        Value::String(monitor.instance.clone()),
    );
    device.insert(
        "monitor-number".into(),
        Value::Number(monitor.number.into()),
    );
    let old_serial = existing
        .and_then(|d| d.get("serial-number"))
        .map(|v| text(Some(v)))
        .unwrap_or_default();
    let serial = if monitor.serial.is_empty() {
        old_serial
    } else {
        monitor.serial.clone()
    };
    device.insert("serial-number".into(), Value::String(serial));
    let vd = if monitor.virtual_desktop.is_empty() {
        NULL_GUID.to_string()
    } else {
        monitor.virtual_desktop.clone()
    };
    device.insert("virtual-desktop".into(), Value::String(vd));

    let mut applied = Map::new();
    applied.insert("uuid".into(), Value::String(layout.uuid.clone()));
    applied.insert("type".into(), Value::String(layout.apply_type.clone()));
    applied.insert("show-spacing".into(), Value::Bool(layout.show_spacing));
    applied.insert("spacing".into(), Value::Number(layout.spacing.into()));
    applied.insert("zone-count".into(), Value::Number(layout.zone_count.into()));
    applied.insert(
        "sensitivity-radius".into(),
        Value::Number(layout.sensitivity_radius.into()),
    );

    let mut entry = Map::new();
    entry.insert("device".into(), Value::Object(device));
    entry.insert("applied-layout".into(), Value::Object(applied));
    Value::Object(entry)
}

pub fn apply_layout(layout: &LayoutView, monitor: &Monitor) -> Result<String, String> {
    if layout.uuid.is_empty() {
        return Err("布局缺少 uuid，无法写入".into());
    }
    if monitor.monitor.is_empty() {
        return Err("显示器信息不完整，无法写入".into());
    }

    let dir = store::config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let file = applied_file();
    let bak = backup_file();

    let mut root = load_or_restore()?;
    let had_old = file.exists();
    if had_old {
        fs::copy(&file, &bak).map_err(|e| format!("备份 applied-layouts.json 失败：{e}"))?;
    }

    let entries = root
        .get("applied-layouts")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut next: Vec<Value> = Vec::with_capacity(entries.len() + 1);
    let mut replaced = false;
    for entry in &entries {
        let matched = entry
            .get("device")
            .map(|device| device_matches(device, monitor))
            .unwrap_or(false);
        if matched {
            if !replaced {
                next.push(build_entry(entry.get("device"), layout, monitor));
                replaced = true;
            }
            continue;
        }
        next.push(entry.clone());
    }
    if !replaced {
        next.push(build_entry(None, layout, monitor));
    }

    let Some(obj) = root.as_object_mut() else {
        return Err("applied-layouts.json 根节点不是对象".into());
    };
    obj.insert("applied-layouts".into(), Value::Array(next));

    let json = serde_json::to_string_pretty(&root).map_err(|e| format!("序列化失败：{e}"))?;
    let tmp = PathBuf::from(format!("{}.tmp", file.display()));
    fs::write(&tmp, &json).map_err(|e| format!("写入临时文件失败：{e}"))?;
    let staged = fs::read_to_string(&tmp).map_err(|e| format!("回读临时文件失败：{e}"))?;
    if staged != json || parse_root(&staged).is_err() {
        let _ = fs::remove_file(&tmp);
        return Err("临时文件回读校验失败".into());
    }
    if let Err(err) = fs::copy(&tmp, &file) {
        let _ = fs::remove_file(&tmp);
        if had_old {
            let _ = fs::copy(&bak, &file);
        }
        return Err(format!(
            "覆盖 applied-layouts.json 失败（已尝试从备份恢复）：{err}"
        ));
    }
    let _ = fs::remove_file(&tmp);

    match verify(&file, layout, monitor) {
        Ok(()) => Ok(crate::i18n::tf(
            "apply_ok",
            &[
                &layout.name,
                &monitor.monitor,
                &monitor.number.to_string(),
                &monitor.instance,
            ],
        )),
        Err(err) => {
            if bak.exists() {
                let _ = fs::copy(&bak, &file);
            } else {
                let _ = fs::remove_file(&file);
            }
            Err(format!("写入后校验失败，已从备份恢复：{err}"))
        }
    }
}

fn verify(file: &PathBuf, layout: &LayoutView, monitor: &Monitor) -> Result<(), String> {
    let raw = fs::read_to_string(file).map_err(|e| format!("回读失败：{e}"))?;
    let root = parse_root(&raw)?;
    let entries = root
        .get("applied-layouts")
        .and_then(|v| v.as_array())
        .ok_or("缺少 applied-layouts 数组")?;
    for entry in entries {
        let device = entry.get("device");
        let matched = device
            .map(|d| {
                text(d.get("monitor")) == monitor.monitor
                    && text(d.get("monitor-instance")) == monitor.instance
                    && number(d.get("monitor-number"), -1) == monitor.number
            })
            .unwrap_or(false);
        if !matched {
            continue;
        }
        let applied = entry.get("applied-layout");
        let uuid_ok = applied
            .and_then(|a| a.get("uuid"))
            .map(|v| text(Some(v)).eq_ignore_ascii_case(&layout.uuid))
            .unwrap_or(false);
        if !uuid_ok {
            return Err("目标显示器的条目 uuid 不匹配".into());
        }
        let Some(a) = applied else {
            return Err("目标显示器的条目缺少 applied-layout".into());
        };
        let type_ok = text(a.get("type")) == layout.apply_type;
        let count_ok = number(a.get("zone-count"), -1) == layout.zone_count;
        let radius_ok = number(a.get("sensitivity-radius"), -1) == layout.sensitivity_radius;
        let spacing_ok = number(a.get("spacing"), i32::MIN) == layout.spacing;
        if !(type_ok && count_ok && radius_ok && spacing_ok) {
            return Err("applied-layout 字段与目标布局不一致".into());
        }
        return Ok(());
    }
    Err("回读文件中找不到目标显示器条目".into())
}
