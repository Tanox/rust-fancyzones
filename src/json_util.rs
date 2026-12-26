//! JSON 读取小工具：布局文件与 applied-layouts.json 共用，保持对缺失/异常字段的容错。

use serde_json::Value;
use std::fs;

use crate::store;

pub fn read_array(file_name: &str, array_name: &str) -> Vec<Value> {
    let path = store::config_dir().join(file_name);
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    match root.get(array_name).and_then(|v| v.as_array()) {
        Some(items) => items.iter().filter(|v| !v.is_null()).cloned().collect(),
        None => Vec::new(),
    }
}

pub fn text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(other) => value_text(other),
        None => String::new(),
    }
}

pub fn value_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

pub fn number(value: Option<&Value>, fallback: i32) -> i32 {
    match value {
        Some(Value::Number(n)) => n
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
            .unwrap_or(fallback),
        Some(Value::String(s)) => s.trim().parse::<i32>().unwrap_or(fallback),
        _ => fallback,
    }
}

pub fn flag(value: Option<&Value>, fallback: bool) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "true" => true,
            "false" => false,
            _ => fallback,
        },
        _ => fallback,
    }
}
