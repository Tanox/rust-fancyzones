//! JSON 读取小工具：布局文件与 applied-layouts.json 共用，保持对缺失/异常字段的容错。

use serde_json::Value;
use std::fs;
use std::io;
use std::path::Path;

use crate::store;

/// 严格读取：文件缺失/缺数组键视为空数组；读失败或解析失败返回 `None`
/// （热加载据此跳过本轮，避免把半截文件当成空配置）。
pub fn read_array_checked(file_name: &str, array_name: &str) -> Option<Vec<Value>> {
    read_array_in(&store::config_dir(), file_name, array_name)
}

pub(crate) fn read_array_in(dir: &Path, file_name: &str, array_name: &str) -> Option<Vec<Value>> {
    let path = dir.join(file_name);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(_) => return None,
    };
    if text.is_empty() {
        return Some(Vec::new());
    }
    let root = serde_json::from_str::<Value>(&text).ok()?;
    if !root.is_object() {
        return None;
    }
    match root.get(array_name) {
        Some(Value::Array(items)) => Some(items.iter().filter(|v| !v.is_null()).cloned().collect()),
        None => Some(Vec::new()),
        Some(_) => None,
    }
}

/// 宽容读取：解析失败按空数组处理（仅用于展示类读取，热加载须用 `read_array_checked`）。
pub fn read_array(file_name: &str, array_name: &str) -> Vec<Value> {
    read_array_checked(file_name, array_name).unwrap_or_default()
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

#[cfg(test)]
#[path = "json_util_tests.rs"]
mod tests;
