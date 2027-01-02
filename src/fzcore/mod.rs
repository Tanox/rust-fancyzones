//! rust-fancyzones 本体（Rust 重写）：Windows 专用，作为单一 `rust-fancyzones.exe` 的
//! `--core` 角色运行。
//! 子模块：设置模型、显示器/工作区、布局像素几何、拖拽吸附、覆盖层、
//! 键盘钩子、编辑器拉起、配置热加载与诊断命令行。

// 本体入口：仅 `app` 供入口按 `--core` 角色调用，其余模块限 crate 内。
pub mod app;
pub(crate) mod app_history;
pub(crate) mod app_id;
pub(crate) mod app_reapply;
pub(crate) mod app_timers;
pub(crate) mod applied;
pub(crate) mod com;
pub(crate) mod commands;
pub(crate) mod default_layouts;
pub(crate) mod desktop;
pub(crate) mod diag;
pub(crate) mod drag;
pub(crate) mod editor;
pub(crate) mod elevation;
pub(crate) mod find_mouse;
pub(crate) mod flash;
pub(crate) mod keyboard;
pub(crate) mod layout_label;
pub(crate) mod messages;
pub(crate) mod monitor;
pub(crate) mod new_window;
pub(crate) mod overlay;
pub(crate) mod overlay_render;
pub(crate) mod probe;
pub(crate) mod probe_canvas;
pub(crate) mod rect;
pub(crate) mod rotation_content;
pub(crate) mod rotation_numbers;
pub(crate) mod rotation_outlines;
pub(crate) mod rotation_preview;
pub(crate) mod settings;
pub(crate) mod state;
pub(crate) mod system_theme;
pub(crate) mod viewport;
pub(crate) mod watch;
pub(crate) mod win_event_hook;
pub(crate) mod win_event_queue;
pub(crate) mod window;
pub(crate) mod window_corner;
pub(crate) mod window_enum;
pub(crate) mod window_props;
pub(crate) mod window_tabs;
pub(crate) mod zones;
