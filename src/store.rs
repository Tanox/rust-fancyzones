//! settings.json 的读写（保留未知键、先备份再原子替换）与布局数据读取。

use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::hotkey::Hotkey;

/// 配置目录（按平台分流：Windows `%LOCALAPPDATA%\...\FancyZones`，macOS/Linux 见 `platform\`）。
pub fn config_dir() -> PathBuf {
    crate::platform::config_dir()
}

pub fn settings_file() -> PathBuf {
    config_dir().join("settings.json")
}

fn backup_path(file: &Path) -> PathBuf {
    PathBuf::from(format!("{}.bak", file.display()))
}

/// JSON 数值/字符串转 i32：超出范围一律回退，禁止 `as i32` 静默截断。
fn value_to_int(value: &Value) -> Option<i32> {
    match value {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i32::try_from(i).ok()
            } else {
                n.as_f64()
                    .filter(|f| {
                        f.fract() == 0.0 && *f >= f64::from(i32::MIN) && *f <= f64::from(i32::MAX)
                    })
                    .map(|f| f as i32)
            }
        }
        Value::String(s) => s.trim().parse::<i32>().ok(),
        _ => None,
    }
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

    fn load_from(file: &Path) -> Self {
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
                if fs::copy(&bak, file).is_ok() {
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

    /// 本体要求 `properties.<id>.value` 包装；老格式直接是值也认。
    fn value_node(&self, id: &str) -> Option<&Value> {
        let props = self.root.get("properties")?.as_object()?;
        match props.get(id) {
            Some(Value::Object(wrapper)) => wrapper.get("value"),
            Some(other) => Some(other),
            None => None,
        }
    }

    pub fn get_bool(&self, id: &str, fallback: bool) -> bool {
        match self.value_node(id) {
            Some(Value::Bool(b)) => *b,
            Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
                "true" => true,
                "false" => false,
                _ => fallback,
            },
            _ => fallback,
        }
    }

    pub fn get_int(&self, id: &str, fallback: i32) -> i32 {
        self.value_node(id)
            .and_then(value_to_int)
            .unwrap_or(fallback)
    }

    pub fn get_string(&self, id: &str, fallback: &str) -> String {
        match self.value_node(id) {
            Some(Value::String(s)) => s.clone(),
            Some(other) => match other {
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => fallback.to_string(),
            },
            None => fallback.to_string(),
        }
    }

    pub fn get_hotkey(&self, id: &str) -> Hotkey {
        let Some(Value::Object(obj)) = self.value_node(id) else {
            return Hotkey::default();
        };
        let flag = |name: &str| obj.get(name).and_then(|v| v.as_bool()).unwrap_or(false);
        Hotkey {
            win: flag("win"),
            ctrl: flag("ctrl"),
            alt: flag("alt"),
            shift: flag("shift"),
            code: obj.get("code").and_then(value_to_int).unwrap_or(0),
        }
    }

    pub fn describe_hotkey(&self, id: &str) -> String {
        match self.value_node(id) {
            Some(Value::Object(_)) => self.get_hotkey(id).describe(),
            _ => "未设置".to_string(),
        }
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
        if let Some(err) = &self.load_error {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("原配置无法读取（{err}），已拒绝覆盖"),
            ));
        }
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let file = settings_file();
        let json = serde_json::to_string_pretty(&self.root)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Self::write_verified(&file, &json)
    }

    /// 备份 → 写临时文件并校验 → 覆盖主文件并校验；失败时尽量从 `.bak` 还原。
    fn write_verified(file: &Path, json: &str) -> io::Result<()> {
        let bak = backup_path(file);
        let had_old = file.exists();
        if had_old {
            fs::copy(file, &bak)?;
        }
        let tmp = PathBuf::from(format!("{}.tmp", file.display()));
        let cleanup = |restore: bool| {
            let _ = fs::remove_file(&tmp);
            if restore && had_old {
                let _ = fs::copy(&bak, file);
            }
        };
        if let Err(err) = fs::write(&tmp, json) {
            cleanup(false);
            return Err(err);
        }
        match fs::read_to_string(&tmp) {
            Ok(staged) if staged == json => {}
            Ok(_) => {
                cleanup(false);
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "临时文件回读内容不一致",
                ));
            }
            Err(err) => {
                cleanup(false);
                return Err(err);
            }
        }
        if let Err(err) = fs::copy(&tmp, file) {
            cleanup(true);
            return Err(err);
        }
        let _ = fs::remove_file(&tmp);
        match fs::read_to_string(file) {
            Ok(written) if written == json => Ok(()),
            _ => {
                cleanup(true);
                Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "写入后回读校验失败，已从备份恢复",
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "fz-store-test-{tag}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn int_values_out_of_range_fall_back() {
        let store = Store::from_text(
            r#"{"properties":{
                "big":{"value":4294967296},
                "float":{"value":12.5},
                "float_ok":{"value":42.0},
                "text":{"value":" 77 "},
                "bad":{"value":"9999999999"}
            }}"#,
        )
        .unwrap();
        assert_eq!(store.get_int("big", -1), -1);
        assert_eq!(store.get_int("float", -1), -1);
        assert_eq!(store.get_int("float_ok", -1), 42);
        assert_eq!(store.get_int("text", -1), 77);
        assert_eq!(store.get_int("bad", -1), -1);
        let hk = Store::from_text(r#"{"properties":{"hk":{"value":{"code":4294967296}}}}"#)
            .unwrap()
            .get_hotkey("hk");
        assert_eq!(hk.code, 0);
    }

    #[test]
    fn corrupt_main_recovers_from_backup() {
        let dir = temp_dir("recover");
        let file = dir.join("settings.json");
        let bak = backup_path(&file);
        let good = r#"{"name":"FancyZones","version":"1.0","properties":{"fancyzones_highlight_opacity":{"value":30}}}"#;
        fs::write(&file, "{ broken").unwrap();
        fs::write(&bak, good).unwrap();
        let store = Store::load_from(&file);
        assert!(store.load_error().is_none());
        assert_eq!(store.get_int("fancyzones_highlight_opacity", 50), 30);
        assert_eq!(fs::read_to_string(&file).unwrap(), good);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_main_and_backup_refuses_overwrite() {
        let dir = temp_dir("refuse");
        let file = dir.join("settings.json");
        let bak = backup_path(&file);
        fs::write(&file, "{ broken").unwrap();
        fs::write(&bak, "also broken").unwrap();
        let store = Store::load_from(&file);
        assert!(store.load_error().is_some());
        assert!(store.save().is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "{ broken");
        assert_eq!(fs::read_to_string(&bak).unwrap(), "also broken");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn write_verified_keeps_previous_backup_and_content() {
        let dir = temp_dir("write");
        let file = dir.join("settings.json");
        fs::write(&file, "old-content").unwrap();
        Store::write_verified(&file, "new-content").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "new-content");
        assert_eq!(
            fs::read_to_string(backup_path(&file)).unwrap(),
            "old-content"
        );
        assert!(!PathBuf::from(format!("{}.tmp", file.display())).exists());
        let _ = fs::remove_dir_all(dir);
    }
}
