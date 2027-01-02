//! Rust 原生布局编辑器（Win32 + GDI）：替代 PowerToys C# WPF 的 `PowerToys.FancyZonesEditor.exe`。
//! 主链路：读取 `custom-layouts.json` → 卡片网格选择（模板卡单击即新建）→ 分区预览
//! → 改名/改间距保存（同步 `applied-layouts.json` 已套用条目）→ 本体热加载生效；
//! 双击卡片把布局套用到目标显示器。
//! 卡片控件（`cards` 及其输入/绘制/同步子模块）见 `editor_cards*.rs`，版面见 `editor_ui_layout.rs`。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

use crate::platform;

#[path = "editor/editor_backbuffer.rs"]
mod backbuffer;
#[path = "editor/editor_canvas.rs"]
mod canvas;
#[path = "editor/editor_canvas_drag.rs"]
mod canvas_drag;
#[path = "editor/editor_canvas_snap.rs"]
mod canvas_snap;
#[path = "editor/editor_canvas_ui.rs"]
mod canvas_ui;
#[path = "editor/editor_cards.rs"]
mod cards;
#[path = "editor/editor_cards_api.rs"]
mod cards_api;
#[path = "editor/editor_cards_geom.rs"]
mod cards_geom;
#[path = "editor/editor_cards_input.rs"]
mod cards_input;
#[path = "editor/editor_cards_keys.rs"]
mod cards_keys;
#[path = "editor/editor_cards_paint.rs"]
mod cards_paint;
#[path = "editor/editor_cards_sync.rs"]
mod cards_sync;
#[path = "editor/editor_cards_window.rs"]
mod cards_window;
#[path = "editor/editor_commands_ops.rs"]
mod command_ops;
#[path = "editor/editor_commands_save.rs"]
mod command_save;
#[path = "editor/editor_commands.rs"]
mod commands;
#[path = "editor/editor_data.rs"]
mod data;
#[path = "editor/editor_default_menu.rs"]
mod default_menu;
#[path = "editor/editor_grid.rs"]
mod grid;
#[path = "editor/editor_grid_ui.rs"]
mod grid_ui;
#[path = "editor/editor_paint.rs"]
mod paint;
#[path = "editor/editor_params.rs"]
pub(crate) mod params;
#[path = "editor/editor_preview.rs"]
mod preview;
#[path = "editor/editor_probe.rs"]
mod probe;
#[path = "editor/editor_thumbs.rs"]
mod thumbs;
#[path = "editor/editor_ui.rs"]
mod ui;
#[path = "editor/editor_ui_layout.rs"]
mod ui_layout;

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
    // SAFETY: 互斥量名宽串是本栈帧局部量、活到调用返回；返回句柄故意不关（进程内活到退出），
    // 紧随其后的 `GetLastError` 必须在同一线程、无其它系统调用插入时读才有效。
    let _mutex = unsafe { CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr())) };
    // SAFETY: 只读线程错误码；必须紧跟 `CreateMutexW` 读，中间不得插入其它系统调用。
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return 0;
    }
    ui::run()
}
