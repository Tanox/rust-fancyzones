//! `Store` 的只读访问器：布尔/整数/字符串/热键读取（兼容本体包装格式与旧格式）。

use serde_json::Value;

use super::store_io::value_to_int;
use super::Store;
use crate::hotkey::Hotkey;

impl Store {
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
}
