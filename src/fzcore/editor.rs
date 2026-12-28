//! 编辑器拉起：按本体格式写 `editor-parameters.json`，以程序目录为工作目录优先启动
//! Rust 原生编辑器 `FancyZonesEditor.exe`，缺失时回退旧的 `PowerToys.FancyZonesEditor.exe`；
//! 编辑器已运行时再次按热键会关闭它（对齐本体切换语义）。

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::platform;
use crate::store;

use super::monitor;
use super::rect::RectExt;
use super::state;

const EDITOR_EXE: &str = "FancyZonesEditor";
const LEGACY_EDITOR_EXE: &str = "PowerToys.FancyZonesEditor";

/// 优先返回程序目录下的 Rust 原生编辑器，缺失时回退旧 WPF 编辑器路径（调用方自行判断存在性）。
pub fn editor_path() -> String {
    let dir = platform::exe_dir();
    let native = format!("{dir}\\{EDITOR_EXE}.exe");
    if Path::new(&native).is_file() {
        return native;
    }
    format!("{dir}\\{LEGACY_EDITOR_EXE}.exe")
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
    let monitors = monitor::all();
    let (settings, serials): (super::settings::Settings, Vec<String>) = state::with(|s| {
        let serials = monitors
            .iter()
            .map(|m| super::applied::serial_for(&s.applied, m))
            .collect();
        (s.settings.clone(), serials)
    });
    let cursor = super::window::cursor_pos();
    let cursor_monitor = monitor::of_point(cursor).map(|m| m.handle);
    let primary = monitors
        .iter()
        .find(|m| m.monitor.primary)
        .map(|m| m.handle);
    let target = if settings.use_cursorpos_editor_startupscreen {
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

/// 切换编辑器：已在运行（新编辑器或旧 WPF 编辑器）则结束它，否则写参数并拉起。
pub fn toggle() {
    for name in [EDITOR_EXE, LEGACY_EDITOR_EXE] {
        if !platform::pids_by_name(name).is_empty() {
            platform::kill_in_dir(name, Path::new(&platform::exe_dir()));
            return;
        }
    }
    if let Err(err) = save_parameters() {
        eprintln!("{err}");
        return;
    }
    let editor = editor_path();
    if !Path::new(&editor).exists() {
        eprintln!("找不到编辑器：{editor}");
        return;
    }
    // 工作目录必须是程序目录，编辑器按相对路径读取配置与资源
    platform::shell_open(&editor, Some(&platform::exe_dir()));
}
