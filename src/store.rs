//! settings.json 的读写（保留未知键、先备份再原子替换）与布局数据读取。

use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::Path;

use crate::hotkey::Hotkey;

#[path = "store_io.rs"]
mod store_io;
pub(crate) use store_io::{backup_path, replace_verified, with_write_lock, write_verified};
// value_to_int 的跨模块使用者只有 Windows 专属的 layout_apply.rs，其它平台不导出，
// 否则非 Windows 编译会因未用导入而失败（-D warnings）。
#[cfg(test)]
pub(crate) use store_io::force_next_tmp;
#[cfg(windows)]
pub(crate) use store_io::value_to_int;
#[path = "store_read.rs"]
mod store_read;

/// 配置目录（按平台分流：Windows `%LOCALAPPDATA%\...\FancyZones`，macOS/Linux 见 `platform\`）。
pub fn config_dir() -> std::path::PathBuf {
    crate::platform::config_dir()
}

pub fn settings_file() -> std::path::PathBuf {
    config_dir().join("settings.json")
}

pub struct Store {
    root: Value,
    load_error: Option<String>,
}

impl Store {
    pub fn load() -> Self {
        Self::load_from(&settings_file())
    }

    /// 读取失败（主文件与备份都不可解析）时的原因；此时 `save` 拒绝覆盖。
    pub fn load_error(&self) -> Option<&str> {
        self.load_error.as_deref()
    }

    pub(crate) fn load_from(file: &Path) -> Self {
        match fs::read_to_string(file) {
            Ok(text) => match Self::from_text(&text) {
                Some(store) => store,
                None => Self::recover_or_error(file, "settings.json 解析失败"),
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                Self::from_root(Value::Object(Map::new()), None)
            }
            Err(err) => Self::with_error(format!("读取 settings.json 失败：{err}")),
        }
    }

    /// 主文件损坏时尝试从 `.bak` 恢复并写回；恢复失败则拒绝后续保存以免覆盖备份。
    fn recover_or_error(file: &Path, reason: &str) -> Self {
        let bak = backup_path(file);
        if let Ok(text) = fs::read_to_string(&bak) {
            if let Some(store) = Self::from_text(&text) {
                if replace_verified(file, &text).is_ok() {
                    return store;
                }
                return Self::with_error(format!("{reason}，从备份恢复写回失败"));
            }
        }
        Self::with_error(format!("{reason}，且没有可用的备份"))
    }

    fn with_error(message: String) -> Self {
        Self::from_root(Value::Object(Map::new()), Some(message))
    }

    /// 从已读到的 JSON 文本构造（缺少 properties 时补空对象）。
    pub fn from_text(text: &str) -> Option<Self> {
        let value = serde_json::from_str::<Value>(text).ok()?;
        if !value.is_object() {
            return None;
        }
        Some(Self::from_root(value, None))
    }

    fn from_root(mut root: Value, load_error: Option<String>) -> Self {
        if let Some(obj) = root.as_object_mut() {
            let has_props = obj
                .get("properties")
                .map(|v| v.is_object())
                .unwrap_or(false);
            if !has_props {
                obj.insert("properties".into(), Value::Object(Map::new()));
            }
            obj.entry("name")
                .or_insert_with(|| Value::String("FancyZones".into()));
            obj.entry("version")
                .or_insert_with(|| Value::String("1.0".into()));
        }

        Self { root, load_error }
    }

    fn set_value(&mut self, id: &str, value: Value) {
        let Some(obj) = self.root.as_object_mut() else {
            return;
        };
        if !obj
            .get("properties")
            .map(|v| v.is_object())
            .unwrap_or(false)
        {
            obj.insert("properties".into(), Value::Object(Map::new()));
        }
        let Some(props) = obj.get_mut("properties").and_then(|v| v.as_object_mut()) else {
            return;
        };
        let mut wrapper = Map::new();
        wrapper.insert("value".into(), value);
        props.insert(id.to_string(), Value::Object(wrapper));
    }

    pub fn set_bool(&mut self, id: &str, value: bool) {
        self.set_value(id, Value::Bool(value));
    }

    pub fn set_int(&mut self, id: &str, value: i32) {
        self.set_value(id, Value::Number(value.into()));
    }

    pub fn set_string(&mut self, id: &str, value: &str) {
        self.set_value(id, Value::String(value.to_string()));
    }

    /// 提权警告气泡「不再提示」写回：关闭 `enable_warnings_elevated_apps`；
    /// 调用方随后通过 `save()` 走 `.bak` 备份与写后校验落盘。
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn disable_elevated_warnings(&mut self) {
        self.set_bool(crate::settings_keys::ENABLE_WARNINGS_ELEVATED_APPS, false);
    }

    pub fn set_hotkey(&mut self, id: &str, hotkey: &Hotkey) {
        let mut obj = Map::new();
        obj.insert("win".into(), Value::Bool(hotkey.win));
        obj.insert("ctrl".into(), Value::Bool(hotkey.ctrl));
        obj.insert("alt".into(), Value::Bool(hotkey.alt));
        obj.insert("shift".into(), Value::Bool(hotkey.shift));
        obj.insert("code".into(), Value::Number(hotkey.code.into()));
        obj.insert("key".into(), Value::String(String::new()));
        self.set_value(id, Value::Object(obj));
    }

    /// 先备份 `.bak`，写 `.tmp` 并回读校验，再覆盖目标文件——覆盖同一路径才会触发本体
    /// 的 FileWatcher，所以不能直接 rename。任意回读失败都从 `.bak` 还原。
    pub fn save(&self) -> io::Result<()> {
        self.save_to(&settings_file())
    }

    /// 写回指定 settings.json 路径（恢复流程使用隔离目录时走同一写层）。
    pub(crate) fn save_to(&self, file: &Path) -> io::Result<()> {
        if let Some(err) = &self.load_error {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("原配置无法读取（{err}），已拒绝覆盖"),
            ));
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_string_pretty(&self.root)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        write_verified(file, &json)
    }
}

/// 合并 `properties`：备份中的键覆盖当前值，当前独有的未知键原样保留。
// 仅备份恢复合并（`backup_restore_merge`）使用，非 Windows 释放构建下无调用方。
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn merge_properties(
    current: &Map<String, Value>,
    incoming: &Map<String, Value>,
) -> Map<String, Value> {
    let mut merged = current.clone();
    for (key, value) in incoming {
        merged.insert(key.clone(), value.clone());
    }
    merged
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
