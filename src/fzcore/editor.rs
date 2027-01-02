//! 编辑器拉起：按本体格式写 `editor-parameters.json`，以程序目录为工作目录、带
//! `--editor` 角色参数启动同一枚 `rust-fancyzones.exe` 的编辑器角色；
//! 编辑器已运行时再次按热键会关闭它（对齐本体切换语义）。

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, MB_ICONWARNING, MB_OK, SMTO_ABORTIFHUNG, SMTO_BLOCK,
};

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

/// 请求本体写编辑器参数时的等待上限（毫秒）。
/// 本体处理该请求要取配置写锁（最长等 5000ms，见 `store_io_lock`），这里的同步等待必须
/// 不小于写锁超时，否则本体还在等锁、编辑器已经带着旧参数打开了。
pub(crate) const EDITOR_PARAMS_WAIT_MS: u32 = 5000;

/// 处理 `WM_APP_EDITOR_PARAMS`：同步写参数并在 `LRESULT` 回执（1 成功 / 0 失败）。
pub(crate) fn on_params_request() -> LRESULT {
    match save_parameters() {
        Ok(()) => LRESULT(1),
        Err(err) => {
            super::app::app_runtime::log(&format!("写编辑器参数失败：{err}"));
            LRESULT(0)
        }
    }
}

/// 按窗口类向本体发同步写参数请求；找不到窗口、超时或回执为 0 时返回 `false`。
fn request_params_to(class: &str, timeout_ms: u32) -> bool {
    let Some(hwnd) = platform::hwnd_by_class(class) else {
        return false;
    };
    let mut result: usize = 0;
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            crate::wm_app_ids::core::WM_APP_EDITOR_PARAMS,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            timeout_ms,
            Some(&mut result),
        )
    };
    sent.0 != 0 && result != 0
}

/// 请求本体同步写 `editor-parameters.json`（本体未运行 / 超时 / 回执为 0 时返回 `false`）。
pub fn request_save_parameters(timeout_ms: u32) -> bool {
    request_params_to(role::CORE_WINDOW_CLASS, timeout_ms)
}

/// 先请本体刷新编辑器参数（≤`EDITOR_PARAMS_WAIT_MS`），再拉起编辑器。
pub fn launch_editor_with_params() -> bool {
    if !request_save_parameters(EDITOR_PARAMS_WAIT_MS) {
        // 本体没运行或超时：编辑器仍按现有的 editor-parameters.json 打开，这里只留一行诊断日志
        super::app::app_runtime::log("请求本体刷新编辑器参数失败，编辑器将按现有参数打开");
    }
    launch_editor()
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
    // 一次性参数文件：走统一写层（写互斥 + 临时文件 + 回读校验），按 EDT-02 裁决不写 `.bak`
    store::replace_verified(&file, &text)
        .map_err(|e| format!("写 editor-parameters.json 失败：{e}"))?;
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
        super::app::app_runtime::log(&format!("写编辑器参数失败：{err}"));
        report_failure(&err);
        return;
    }
    if !launch_editor() {
        let path = editor_path();
        super::app::app_runtime::log(&format!("无法启动编辑器：{path}"));
        report_failure(&crate::i18n::tf("tray_no_editor_body", &[&path]));
    }
}

/// 热键路径没有托盘气泡可用：起不来时弹一次警告框，否则用户只会看到「按了没反应」。
///
/// 托盘菜单路径（`tray_actions::open_editor`）自己出气泡，不走这里。
fn report_failure(detail: &str) {
    let _guard = crate::reentry::ModalGuard::enter();
    platform::msg(
        None,
        detail,
        crate::i18n::t("tray_editor_failed"),
        MB_OK | MB_ICONWARNING,
    );
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
