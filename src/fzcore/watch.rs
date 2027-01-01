//! 配置热加载：轮询配置文件两级指纹（长度 + mtime 预筛，变化后才算内容哈希），
//! 内容变化时重载设置与布局。

use std::path::Path;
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

/// 文件指纹：长度 + mtime 纳秒 + FNV-1a 64 位内容哈希。
/// 长度与 mtime 都未变时直接复用缓存，不读盘不重算哈希（400ms 轮询的常态路径）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    len: u64,
    mtime: u64,
    hash: u64,
}

#[derive(Default)]
pub struct Watcher {
    stamps: Vec<Option<Stamp>>,
}

fn meta(path: &Path) -> Option<(u64, u64)> {
    let md = std::fs::metadata(path).ok()?;
    let mtime = md
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    Some((md.len(), mtime))
}

/// 取指纹：`cached` 的 (len, mtime) 与当前元数据一致时直接复用，否则读内容算哈希。
/// 半截覆盖时会先读到不同哈希，补写完成后还能再触发一次重载。
fn stamp(path: &Path, cached: Option<&Stamp>) -> Option<Stamp> {
    let (len, mtime) = meta(path)?;
    if let Some(old) = cached {
        if old.len == len && old.mtime == mtime {
            return Some(*old);
        }
    }
    let bytes = std::fs::read(path).ok()?;
    Some(Stamp {
        len: bytes.len() as u64,
        mtime,
        hash: crate::fnv::fnv1a64(&bytes),
    })
}

impl Watcher {
    pub fn new() -> Self {
        Self::new_in(&store::config_dir())
    }

    fn new_in(dir: &Path) -> Self {
        Self {
            stamps: WATCHED
                .iter()
                .map(|name| stamp(&dir.join(name), None))
                .collect(),
        }
    }

    /// 扫描并更新指纹；返回 `true` 表示有任一配置文件内容变化。
    /// 只有内容哈希（或存在性）变化才算变化——同内容重写只刷新 mtime，不触发重载。
    fn scan(&mut self, dir: &Path) -> bool {
        if self.stamps.len() != WATCHED.len() {
            self.stamps.resize(WATCHED.len(), None);
        }
        let mut changed = false;
        for (i, name) in WATCHED.iter().enumerate() {
            let current = stamp(&dir.join(name), self.stamps[i].as_ref());
            if self.stamps[i] == current {
                continue;
            }
            changed |= match (self.stamps[i], current) {
                (Some(old), Some(new)) => old.len != new.len || old.hash != new.hash,
                (None, None) => false,
                _ => true,
            };
            self.stamps[i] = current;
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
pub(crate) use events::{start_events, stop_events, WM_APP_CONFIG_CHANGED};

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
