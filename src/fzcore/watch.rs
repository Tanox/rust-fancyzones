//! 配置热加载：轮询配置文件修改时间与长度，变化时重载设置与布局。

use std::path::PathBuf;
use std::time::UNIX_EPOCH;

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
    stamps: Vec<Option<(u128, u64)>>,
}

fn stamp(path: &PathBuf) -> Option<(u128, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some((mtime, meta.len()))
}

impl Watcher {
    pub fn new() -> Self {
        let dir = store::config_dir();
        Self {
            stamps: WATCHED.iter().map(|name| stamp(&dir.join(name))).collect(),
        }
    }

    /// 返回 `true` 表示有任一配置文件发生变化（已重载设置与布局）。
    pub fn poll(&mut self) -> bool {
        let dir = store::config_dir();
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
        if changed {
            state::reload_settings();
            state::reload_applied();
        }
        changed
    }
}
