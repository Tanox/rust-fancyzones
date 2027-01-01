//! 安装目录的中间文件清理：更新中断、旧映像仍被占用时会留下 `.fznew` / `.fzold*`。
//! 这些文件不影响运行，但会让安装目录变脏，也可能在下次更新时被误认成待替换目标。

use std::path::Path;

/// 删除目录内遗留的 `.fznew` / `.fzold*` 文件，返回成功删除的数量。
/// 仍被占用的（旧映像还在跑）删不掉就跳过，下次启动再清。
pub(super) fn sweep(dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.contains(".fznew") && !name.contains(".fzold") {
            continue;
        }
        if std::fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
#[path = "install_win_sweep_tests.rs"]
mod tests;
