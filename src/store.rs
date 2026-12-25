//! settings.json 的读写（保留未知键、先备份再原子替换）与布局数据读取。

use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;

use crate::hotkey::Hotkey;

/// 配置目录。`FANCYZONES_CONFIG_DIR` 只用于开发/验收时指向临时副本，
/// 免得测试写坏真实配置。
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("FANCYZONES_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(local)
        .join("Microsoft")
        .join("PowerToys")
        .join("FancyZones")
}

pub fn settings_file() -> PathBuf {
    config_dir().join("settings.json")
}

pub struct Store {
    root: Value,
}

impl Store {
    pub fn load() -> Self {
        let parsed = fs::read_to_string(settings_file())
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());

        let mut root = match parsed {
            Some(Value::Object(map)) => Value::Object(map),
            _ => Value::Object(Map::new()),
        };

        let obj = root.as_object_mut().unwrap();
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

        Self { root }
    }

    fn props(&self) -> &Map<String, Value> {
        self.root
            .get("properties")
            .and_then(|v| v.as_object())
            .expect("properties 一定是对象")
    }

    /// 本体要求 `properties.<id>.value` 包装；老格式直接是值也认。
    fn value_node(&self, id: &str) -> Option<&Value> {
        match self.props().get(id) {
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
        match self.value_node(id) {
            Some(Value::Number(n)) => {
                if let Some(i) = n.as_i64() {
                    i as i32
                } else if let Some(f) = n.as_f64() {
                    if f.fract() == 0.0 {
                        f as i32
                    } else {
                        fallback
                    }
                } else {
                    fallback
                }
            }
            Some(Value::String(s)) => s.trim().parse::<i32>().unwrap_or(fallback),
            _ => fallback,
        }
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
            code: obj.get("code").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        }
    }

    pub fn describe_hotkey(&self, id: &str) -> String {
        match self.value_node(id) {
            Some(Value::Object(_)) => self.get_hotkey(id).describe(),
            _ => "未设置".to_string(),
        }
    }

    fn set_value(&mut self, id: &str, value: Value) {
        let mut wrapper = Map::new();
        wrapper.insert("value".into(), value);
        self.root
            .get_mut("properties")
            .and_then(|v| v.as_object_mut())
            .expect("properties 一定是对象")
            .insert(id.to_string(), Value::Object(wrapper));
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

    /// 先备份 `.bak`，写 `.tmp`，再覆盖目标文件——覆盖同一路径才会触发本体
    /// 的 FileWatcher，所以不能直接 rename。
    pub fn save(&self) -> std::io::Result<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;

        let file = settings_file();
        if file.exists() {
            let _ = fs::copy(&file, PathBuf::from(format!("{}.bak", file.display())));
        }

        let json = serde_json::to_string_pretty(&self.root)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = PathBuf::from(format!("{}.tmp", file.display()));
        fs::write(&tmp, json)?;
        fs::copy(&tmp, &file)?;
        let _ = fs::remove_file(&tmp);
        Ok(())
    }
}
