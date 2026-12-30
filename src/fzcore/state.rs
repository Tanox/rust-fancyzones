//! 本体全局状态：设置、已应用布局条目、布局热键与已吸附窗口记录。
//! 用全局互斥锁承载，供窗口事件钩子 / 键盘钩子 / 消息循环共享。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, RwLock};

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
    /// `layout-hotkeys.json`：`key`（数字 0–9，非 VK 码）→ 布局 uuid。
    pub layout_hotkeys: Vec<(i32, String)>,
    /// 已吸附窗口（窗口句柄 → 所在显示器与分区）。
    pub snapped: HashMap<isize, Assignment>,
    /// 最近聚焦过的分区（供「新窗口回到上次分区」使用）。
    pub last_zone: Option<Assignment>,
}

static STATE: OnceLock<Mutex<CoreState>> = OnceLock::new();

/// 钩子回调使用的只读快照，避免在低层钩子中等待主状态锁并深拷贝。
pub struct HookSnapshot {
    pub settings: Settings,
    pub layout_hotkeys: Vec<(i32, String)>,
}

static SNAPSHOT: OnceLock<RwLock<Option<Arc<HookSnapshot>>>> = OnceLock::new();

fn snapshot_cell() -> &'static RwLock<Option<Arc<HookSnapshot>>> {
    SNAPSHOT.get_or_init(|| RwLock::new(None))
}

fn publish_snapshot(state: &CoreState) {
    let next = Arc::new(HookSnapshot {
        settings: state.settings.clone(),
        layout_hotkeys: state.layout_hotkeys.clone(),
    });
    *snapshot_cell().write().unwrap_or_else(|e| e.into_inner()) = Some(next);
}

/// 修改状态后刷新钩子快照（测试与显式更新设置时使用）。
#[cfg(test)]
pub fn refresh_hook_snapshot() {
    with(|s| publish_snapshot(s));
}

/// 取钩子快照；只在配置重载时写入，读取方不接触主状态锁。
pub fn hook_snapshot() -> Arc<HookSnapshot> {
    let cached = snapshot_cell()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    if let Some(snap) = cached {
        return snap;
    }
    with(|state| {
        publish_snapshot(state);
        snapshot_cell()
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .unwrap_or_else(|| {
                Arc::new(HookSnapshot {
                    settings: Settings::default(),
                    layout_hotkeys: Vec::new(),
                })
            })
    })
}

pub fn load_layout_hotkeys() -> Vec<(i32, String)> {
    try_load_layout_hotkeys().unwrap_or_default()
}

fn try_load_layout_hotkeys() -> Option<Vec<(i32, String)>> {
    Some(
        read_array_checked("layout-hotkeys.json", "layout-hotkeys")?
            .iter()
            .filter_map(|node| {
                let key = number(node.get("key"), -1);
                let uuid = text(node.get("layout-id"));
                if !(0..=9).contains(&key) || uuid.is_empty() {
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
        last_zone: None,
    }
}

pub fn with<T>(f: impl FnOnce(&mut CoreState) -> T) -> T {
    let mutex = STATE.get_or_init(|| {
        let state = init();
        publish_snapshot(&state);
        Mutex::new(state)
    });
    let mut guard: MutexGuard<CoreState> = mutex.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

pub fn reload_settings() {
    // 主文件与备份都解析失败（如读到写盘半截内容）时保留旧设置，等下一次轮询重试
    if let Some(settings) = Settings::try_load() {
        with(|s| {
            s.settings = settings;
            publish_snapshot(s);
        });
    }
}

pub fn reload_applied() {
    // 配置/布局文件可能变化，清空自定义布局类型缓存后再刷新
    super::zones::invalidate_custom_cache();
    super::default_layouts::invalidate();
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
        publish_snapshot(s);
    });
}
