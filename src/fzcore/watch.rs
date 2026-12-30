//! 配置热加载：轮询配置文件内容指纹（长度 + FNV-1a 哈希），变化时重载设置与布局。

use std::path::{Path, PathBuf};

use crate::store;

use super::state;

const WATCHED: [&str; 5] = [
    "settings.json",
    "applied-layouts.json",
    "custom-layouts.json",
    "default-layouts.json",
    "layout-hotkeys.json",
];

#[derive(Default)]
pub struct Watcher {
    stamps: Vec<Option<(u64, u64)>>,
}

/// 内容指纹：长度 + FNV-1a 64 位哈希。只比 mtime/长度会漏掉同长度同刻度内的改写，
/// 且半截覆盖时会先读到不同哈希，补写完成后还能再触发一次重载。
fn stamp(path: &PathBuf) -> Option<(u64, u64)> {
    let bytes = std::fs::read(path).ok()?;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in &bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    Some((bytes.len() as u64, hash))
}

impl Watcher {
    pub fn new() -> Self {
        Self::new_in(&store::config_dir())
    }

    fn new_in(dir: &Path) -> Self {
        Self {
            stamps: WATCHED.iter().map(|name| stamp(&dir.join(name))).collect(),
        }
    }

    /// 扫描并更新指纹；返回 `true` 表示有任一配置文件内容变化。
    fn scan(&mut self, dir: &Path) -> bool {
        let mut changed = false;
        for (i, name) in WATCHED.iter().enumerate() {
            let current = stamp(&dir.join(name));
            if self.stamps.get(i) != Some(&current) {
                if self.stamps.len() <= i {
                    self.stamps.resize(i + 1, None);
                }
                self.stamps[i] = current;
                changed = true;
            }
        }
        changed
    }

    /// 返回 `true` 表示有任一配置文件发生变化（解析失败的半截文件会在下一次轮询重新触发）。
    pub fn poll(&mut self) -> bool {
        let changed = self.scan(&store::config_dir());
        if changed {
            state::reload_settings();
            state::reload_applied();
        }
        changed
    }
}

#[path = "watch_event.rs"]
mod events;
pub(crate) use events::{start_events, WM_APP_CONFIG_CHANGED};

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
