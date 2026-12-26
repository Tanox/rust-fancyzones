//! 本体全局状态：设置、已应用布局条目、布局热键与已吸附窗口记录。
//! 用全局互斥锁承载，供窗口事件钩子 / 键盘钩子 / 消息循环共享。

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::json_util::{number, read_array_checked, text};

use super::applied::{load_entries, AppliedEntry};
use super::settings::Settings;

#[derive(Clone, Debug)]
pub struct Assignment {
    pub monitor: isize,
    pub zones: Vec<usize>,
}

pub struct CoreState {
    pub settings: Settings,
    pub applied: Vec<AppliedEntry>,
    /// `layout-hotkeys.json`：`key`（VK 码）→ 布局 uuid。
    pub layout_hotkeys: Vec<(i32, String)>,
    /// 已吸附窗口（窗口句柄 → 所在显示器与分区）。
    pub snapped: HashMap<isize, Assignment>,
}

static STATE: OnceLock<Mutex<CoreState>> = OnceLock::new();

pub fn load_layout_hotkeys() -> Vec<(i32, String)> {
    try_load_layout_hotkeys().unwrap_or_default()
}

fn try_load_layout_hotkeys() -> Option<Vec<(i32, String)>> {
    Some(
        read_array_checked("layout-hotkeys.json", "layout-hotkeys")?
            .iter()
            .filter_map(|node| {
                let key = number(node.get("key"), 0);
                let uuid = text(node.get("layout-id"));
                if key == 0 || uuid.is_empty() {
                    None
                } else {
                    Some((key, uuid))
                }
            })
            .collect(),
    )
}

fn init() -> CoreState {
    CoreState {
        settings: Settings::load(),
        applied: load_entries(),
        layout_hotkeys: load_layout_hotkeys(),
        snapped: HashMap::new(),
    }
}

pub fn with<T>(f: impl FnOnce(&mut CoreState) -> T) -> T {
    let mutex = STATE.get_or_init(|| Mutex::new(init()));
    let mut guard: MutexGuard<CoreState> = mutex.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

pub fn reload_settings() {
    // 主文件与备份都解析失败（如读到写盘半截内容）时保留旧设置，等下一次轮询重试
    if let Some(settings) = Settings::try_load() {
        with(|s| s.settings = settings);
    }
}

pub fn reload_applied() {
    // 各文件独立判断：解析失败的跳过更新，其余照常刷新
    let applied = super::applied::try_load_entries();
    let hotkeys = try_load_layout_hotkeys();
    if applied.is_none() && hotkeys.is_none() {
        return;
    }
    with(|s| {
        if let Some(applied) = applied {
            s.applied = applied;
        }
        if let Some(hotkeys) = hotkeys {
            s.layout_hotkeys = hotkeys;
        }
    });
}
