//! 备份文件格式（零新依赖）：UTF-8 JSON + FNV-1a 64 校验和。
//! 口径与 `src/fzcore/watch.rs` 一致：`hex(fnv1a64(serde_json::to_string(&parse::<Value>(content))))`。

use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const FORMAT: &str = "rust-fancyzones-backup";
pub const FORMAT_VERSION: u64 = 1;
pub const SOURCE: &str = "desktop-settings-panel";
pub const BACKUP_FILES: [&str; 6] = [
    "settings.json",
    "custom-layouts.json",
    "default-layouts.json",
    "applied-layouts.json",
    "layout-hotkeys.json",
    "app-zone-history.json",
];

/// 单文件备份条目：`checksum` 为规范化内容的 FNV-1a 64 十六进制，`content` 为原文件文本。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupEntry {
    pub checksum: String,
    pub content: String,
}

/// 解析成功即表示格式、版本与全部条目校验和均通过。
#[derive(Clone, Debug)]
pub struct BackupFile {
    pub format: String,
    pub format_version: u64,
    pub app_version: String,
    pub created_at: String,
    pub source: String,
    pub entries: BTreeMap<String, BackupEntry>,
}

/// FNV-1a 64 位哈希的十六进制表示（与 `fzcore/watch.rs::stamp` 同算法）。
pub fn fnv1a64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// 按 JSON 值规范化文件文本，供 checksum 与差异比较共用。
pub fn canonical_json(content: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(content).map_err(|err| format!("内容不是合法 JSON：{err}"))?;
    serde_json::to_string(&value).map_err(|err| format!("JSON 序列化失败：{err}"))
}

pub fn entry_checksum(content: &str) -> Result<String, String> {
    Ok(fnv1a64_hex(canonical_json(content)?.as_bytes()))
}

/// 本地 RFC3339 时间戳（含 `+HH:MM` 偏移），由 `SystemTime` + `GetLocalTime` 推导。
pub fn local_rfc3339() -> String {
    let utc_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (year, month, day, hour, minute, second) = local_parts(utc_secs);
    let local_secs = days_from_civil(year, month, day) * 86_400
        + i64::from(hour) * 3600
        + i64::from(minute) * 60
        + i64::from(second);
    let offset = (local_secs - utc_secs + 30) / 60;
    let sign = if offset < 0 { '-' } else { '+' };
    let abs = offset.abs();
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{sign}{:02}:{:02}",
        abs / 60,
        abs % 60
    )
}

/// 文件名用的本地时间戳 `YYYYMMDD-HHMMSS`。
pub fn local_stamp() -> String {
    let stamp = local_rfc3339();
    format!(
        "{}-{}-{}",
        stamp.get(0..4).unwrap_or("1970"),
        stamp.get(5..7).unwrap_or("01"),
        stamp.get(8..10).unwrap_or("01")
    )
    .replace('-', "")
        + "-"
        + &stamp.get(11..19).unwrap_or("00:00:00").replace(':', "")
}

#[cfg(windows)]
fn local_parts(_utc_secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (
        i64::from(st.wYear),
        u32::from(st.wMonth),
        u32::from(st.wDay),
        u32::from(st.wHour),
        u32::from(st.wMinute),
        u32::from(st.wSecond),
    )
}

#[cfg(not(windows))]
fn local_parts(utc_secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = utc_secs.div_euclid(86_400);
    let rem = utc_secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        yoe + era * 400 + i64::from(m <= 2),
        m as u32,
        d as u32,
        (rem / 3600) as u32,
        ((rem % 3600) / 60) as u32,
        (rem % 60) as u32,
    )
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = i64::from((153 * mp + 2) / 5) + i64::from(day) - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// 从配置目录读取 6 个配置文件中存在的项并生成备份 JSON 文本。
pub fn build_backup(dir: &Path, app_version: &str) -> Result<String, String> {
    let mut entries = Map::new();
    for name in BACKUP_FILES {
        let content = match fs::read_to_string(dir.join(name)) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("读取 {name} 失败：{err}")),
        };
        let checksum =
            entry_checksum(&content).map_err(|err| format!("{name} 无法纳入备份：{err}"))?;
        let mut item = Map::new();
        item.insert("checksum".into(), Value::String(checksum));
        item.insert("content".into(), Value::String(content));
        entries.insert((*name).into(), Value::Object(item));
    }
    if entries.is_empty() {
        return Err("没有可备份的配置文件".into());
    }
    let mut root = Map::new();
    root.insert("format".into(), Value::String(FORMAT.into()));
    root.insert("format_version".into(), Value::from(FORMAT_VERSION));
    root.insert("app_version".into(), Value::String(app_version.into()));
    root.insert("created_at".into(), Value::String(local_rfc3339()));
    root.insert("source".into(), Value::String(SOURCE.into()));
    root.insert("entries".into(), Value::Object(entries));
    serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|err| format!("备份 JSON 序列化失败：{err}"))
}

/// 解析并完整校验备份：format、format_version、条目白名单、JSON 内容与 checksum。
pub fn parse_backup(text: &str) -> Result<BackupFile, String> {
    let root: Value =
        serde_json::from_str(text).map_err(|err| format!("备份不是合法 JSON：{err}"))?;
    let Some(obj) = root.as_object() else {
        return Err("备份根节点不是对象".into());
    };
    let get_str = |key: &str| -> Result<String, String> {
        obj.get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("备份缺少字符串字段 {key}"))
    };
    let format = get_str("format")?;
    if format != FORMAT {
        return Err(format!("不是本应用的备份文件（format={format}）"));
    }
    let version = obj
        .get("format_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| "备份格式版本无效".to_string())?;
    if version > FORMAT_VERSION {
        return Err(format!(
            "备份格式版本 {version} 高于当前支持的版本 {FORMAT_VERSION}"
        ));
    }
    if version < FORMAT_VERSION {
        return Err(format!("备份格式版本 {version} 过旧，无法恢复"));
    }
    let (app_version, created_at) = (get_str("app_version")?, get_str("created_at")?);
    let source = get_str("source").unwrap_or_else(|_| SOURCE.into());
    let entries_obj = obj
        .get("entries")
        .and_then(Value::as_object)
        .ok_or_else(|| "备份缺少 entries 对象".to_string())?;
    let mut entries = BTreeMap::new();
    for (name, value) in entries_obj {
        if !BACKUP_FILES.contains(&name.as_str()) {
            return Err(format!("备份包含未知的配置项：{name}"));
        }
        let entry = value
            .as_object()
            .ok_or_else(|| format!("{name} 的备份条目不是对象"))?;
        let checksum = entry
            .get("checksum")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{name} 缺少 checksum"))?;
        let content = entry
            .get("content")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{name} 缺少 content"))?;
        if entry_checksum(content).map_err(|err| format!("{name}：{err}"))? != checksum {
            return Err(format!("{name} 校验和不匹配（备份损坏或被篡改）"));
        }
        entries.insert(
            name.clone(),
            BackupEntry {
                checksum: checksum.into(),
                content: content.into(),
            },
        );
    }
    Ok(BackupFile {
        format,
        format_version: version,
        app_version,
        created_at,
        source,
        entries,
    })
}

#[cfg(test)]
#[path = "backup_format_tests.rs"]
mod tests;
