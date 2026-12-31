//! 更新结果回执：更新助手在拉起托盘前写入，重启后的托盘读取一次并提示。
//! 只在失败时写回执——成功不打扰用户，失败不再静默回到旧版。

use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::temp_dir().join("rust-fancyzones-update")
}

fn path() -> PathBuf {
    root().join("apply-result.txt")
}

/// 助手开始覆盖前清掉上一次遗留的回执，避免旧失败原因被重复提示。
pub(super) fn clear() {
    let _ = std::fs::remove_file(path());
}

/// 记录失败原因（覆盖失败或新版无法启动）。
pub(super) fn write_failure(reason: &str) {
    let _ = std::fs::create_dir_all(root());
    let _ = std::fs::write(path(), reason.as_bytes());
}

/// 读取并删除上次更新留下的失败原因；无回执返回 `None`。
pub fn take_failure() -> Option<String> {
    let text = std::fs::read_to_string(path()).ok()?;
    let _ = std::fs::remove_file(path());
    let text = text.trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}
