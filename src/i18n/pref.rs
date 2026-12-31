//! 界面语言偏好文件 `language.json`：独立于 `settings.json`（45 键合同不变），
//! 写盘统一走 `store::write_verified`（备份 + 临时文件 + 回读校验 + 写锁）。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::lang::Lang;
use super::runtime::Choice;

const FILE_NAME: &str = "language.json";
const VERSION: u64 = 1;

/// 偏好文件路径：`config_dir()/language.json`（`RUST_FANCYZONES_CONFIG_DIR` 自动隔离）。
pub(super) fn path() -> PathBuf {
    crate::store::config_dir().join(FILE_NAME)
}

/// 读取偏好；文件缺失、损坏、未知值或版本不符一律返回 `Choice::System`，不报错。
pub(super) fn load() -> Choice {
    load_in(&path()).unwrap_or(Choice::System)
}

/// 显式路径读取：文件缺失或不可解析返回 `None`；`"system"` 与未知语言值均返回 `Some(System)`。
pub(super) fn load_in(file: &Path) -> Option<Choice> {
    let text = fs::read_to_string(file).ok()?;
    parse(&text)
}

/// 写入偏好到默认路径。
pub(super) fn write(choice: Choice) -> io::Result<()> {
    write_to(&path(), choice)
}

/// 写入指定路径（测试用）：先确保父目录存在，再交给校验写层。
pub(super) fn write_to(file: &Path, choice: Choice) -> io::Result<()> {
    if let Some(parent) = file.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    crate::store::write_verified(file, &render(choice))
}

/// 渲染偏好文件内容：2 空格缩进、UTF-8 无 BOM、结尾换行。
pub(super) fn render(choice: Choice) -> String {
    let language = match choice {
        Choice::System => "system",
        Choice::Lang(lang) => lang.code(),
    };
    format!("{{\n  \"version\": {VERSION},\n  \"language\": \"{language}\"\n}}\n")
}

/// 解析偏好文件：非 JSON / 非对象 / 版本不符 / 缺字段 → `None`；
/// 未知 `language` 值 → `Some(Choice::System)`（与「跟随系统」共用同一出口）。
pub(super) fn parse(text: &str) -> Option<Choice> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    if object.get("version").and_then(|v| v.as_u64()) != Some(VERSION) {
        return None;
    }
    let raw = object.get("language")?.as_str()?.trim();
    if raw.eq_ignore_ascii_case("system") {
        return Some(Choice::System);
    }
    Some(
        Lang::from_code(raw)
            .map(Choice::Lang)
            .unwrap_or(Choice::System),
    )
}
