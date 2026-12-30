//! Rust 原生布局编辑器（Win32 + GDI）：替代 PowerToys C# WPF 的 `PowerToys.FancyZonesEditor.exe`。
//! 最小闭环：读取 `custom-layouts.json` → 列表选择 → 分区预览 → 改名/改间距保存
//! （同步 `applied-layouts.json` 已套用条目）→ 本体热加载生效。
//! 卡片几何与缩略图模块（`cards_geom` / `thumbs`）的消费者是 T-88c T02 的卡片控件（尚未接入），
//! 本轮先以 `#[cfg(test)]` 挂载保住既有单测；T-88c T02 启用时只删两处 `#[cfg(test)]`。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

use crate::platform;

#[path = "editor_backbuffer.rs"]
mod backbuffer;
#[path = "editor_canvas.rs"]
mod canvas;
#[path = "editor_canvas_drag.rs"]
mod canvas_drag;
#[path = "editor_canvas_snap.rs"]
mod canvas_snap;
#[path = "editor_canvas_ui.rs"]
mod canvas_ui;
#[cfg(test)]
#[path = "editor_cards_geom.rs"]
mod cards_geom;
#[path = "editor_commands_ops.rs"]
mod command_ops;
#[path = "editor_commands_save.rs"]
mod command_save;
#[path = "editor_commands.rs"]
mod commands;
#[path = "editor_data.rs"]
mod data;
#[path = "editor_default_menu.rs"]
mod default_menu;
#[path = "editor_grid.rs"]
mod grid;
#[path = "editor_grid_ui.rs"]
mod grid_ui;
#[path = "editor_paint.rs"]
mod paint;
#[path = "editor_params.rs"]
pub(crate) mod params;
#[path = "editor_preview.rs"]
mod preview;
#[path = "editor_probe.rs"]
mod probe;
#[path = "editor_template_menu.rs"]
mod template_menu;
#[cfg(test)]
#[path = "editor_thumbs.rs"]
mod thumbs;
#[path = "editor_ui.rs"]
mod ui;

/// 编辑器角色入口（由入口在 `--editor` 后调用）：`--version` / `--probe` 走控制台输出，其余打开编辑器窗口。
pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a.starts_with("--")) {
        platform::setup_console();
        if args.iter().any(|a| a == "--probe") {
            return if probe::run() == 0 { 0 } else { 1 };
        }
        if args.iter().any(|a| a == "--version") {
            platform::out(&format!(
                "rust-fancyzones-editor {}\n",
                env!("CARGO_PKG_VERSION")
            ));
            return 0;
        }
    }
    // 编辑器只保留一个实例（重复打开时直接退出，已有窗口保持原样）
    let mutex_name = platform::wide("Local\\rust-fancyzones-editor_InstanceMutex");
    let _mutex = unsafe { CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr())) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return 0;
    }
    ui::run()
}
