//! 编辑器拉起：按本体格式写 `editor-parameters.json`，以程序目录为工作目录、带
//! `--editor` 角色参数启动同一枚 `rust-fancyzones.exe` 的编辑器角色；
//! 编辑器已运行时再次按热键会关闭它（对齐本体切换语义）。

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::platform;
use crate::role;
use crate::store;

use super::monitor;
use super::rect::RectExt;
use super::state;

/// 返回程序目录下的主程序路径（三个角色共用同一枚 `rust-fancyzones.exe`）。
pub fn editor_path() -> String {
    format!("{}\\rust-fancyzones.exe", platform::exe_dir())
}

/// 以 `--editor` 角色拉起编辑器（工作目录必须是程序目录，编辑器按相对路径读取配置与资源）。
pub fn launch_editor() -> bool {
    platform::shell_open_args(
        &editor_path(),
        role::EDITOR_FLAG,
        Some(&platform::exe_dir()),
    )
}

fn monitor_json(m: &monitor::MonitorGeom, serial: &str, selected: bool) -> Value {
    json!({
        "monitor": m.monitor.monitor,
        "monitor-instance-id": m.monitor.instance,
        "monitor-serial-number": serial,
        "monitor-number": m.monitor.number,
        "virtual-desktop": m.monitor.virtual_desktop,
        "dpi": m.dpi,
        "top-coordinate": m.work.top,
        "left-coordinate": m.work.left,
        "work-area-width": m.work.width(),
        "work-area-height": m.work.height(),
        "monitor-width": m.monitor.width,
        "monitor-height": m.monitor.height,
        "is-selected": selected,
    })
}

/// 生成并写入 `editor-parameters.json`。
pub fn save_parameters() -> Result<(), String> {
    let settings = state::with(|s| s.settings.clone());
    // 跨显示器分区：编辑器只看到一个合并工作区（上游 EditorParameters 同理）
    let monitors: Vec<monitor::MonitorGeom> = if settings.span_zones_across_monitors {
        super::viewport::combined().into_iter().collect()
    } else {
        monitor::all()
    };
    let serials: Vec<String> = state::with(|s| {
        monitors
            .iter()
            .map(|m| super::applied::serial_for(&s.applied, m))
            .collect()
    });
    let cursor = super::window::cursor_pos();
    let cursor_monitor = monitor::of_point(cursor).map(|m| m.handle);
    let primary = monitors
        .iter()
        .find(|m| m.monitor.primary)
        .map(|m| m.handle);
    let target = if settings.span_zones_across_monitors {
        // 合并工作区是唯一视口，直接选中
        monitors.first().map(|m| m.handle)
    } else if settings.use_cursorpos_editor_startupscreen {
        cursor_monitor.or(primary)
    } else {
        primary.or(cursor_monitor)
    };
    let list: Vec<Value> = monitors
        .iter()
        .zip(serials.iter())
        .map(|(m, serial)| monitor_json(m, serial, Some(m.handle) == target))
        .collect();
    let root = json!({
        "process-id": std::process::id(),
        "span-zones-across-monitors": settings.span_zones_across_monitors,
        "monitors": list,
    });
    let dir = store::config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let file = dir.join("editor-parameters.json");
    let text = serde_json::to_string(&root).map_err(|e| e.to_string())?;
    let tmp = dir.join("editor-parameters.json.tmp");
    fs::write(&tmp, text).map_err(|e| format!("写 editor-parameters.json 失败：{e}"))?;
    fs::copy(&tmp, &file).map_err(|e| format!("覆盖 editor-parameters.json 失败：{e}"))?;
    let _ = fs::remove_file(&tmp);
    Ok(())
}

/// 切换编辑器：已在运行则结束它，否则写参数并拉起。
pub fn toggle() {
    let exe_dir = platform::exe_dir();
    let dir = Path::new(&exe_dir);
    if !platform::pids_by_class(role::EDITOR_WINDOW_CLASS).is_empty() {
        platform::kill_class_in_dir(role::EDITOR_WINDOW_CLASS, dir);
        return;
    }
    if let Err(err) = save_parameters() {
        eprintln!("{err}");
        return;
    }
    if !launch_editor() {
        eprintln!("无法启动编辑器：{}", editor_path());
    }
}
