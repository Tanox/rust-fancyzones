//! 更新临时工作目录的创建与过期目录清理。

use std::path::PathBuf;

/// 每次更新的独立工作目录（位于系统临时目录，带时间戳避免可预测路径冲突）。
pub fn new_workdir() -> PathBuf {
    let root = std::env::temp_dir().join("rust-fancyzones-update");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = root.join(format!("work-{}-{stamp}", std::process::id()));
    // 不做预删：pid + 纳秒时间戳已保证路径唯一，预删反而可能顺着被替换的链接删到别处
    dir
}

/// 创建更新工作目录；Unix 下限定为仅属主可访问（0700），避免其它本机用户读写或替换下载包。
pub fn ensure_workdir(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// 启动后延迟清理过期的更新临时目录（等更新助手退出并释放自身文件）。
/// 只清理超过 24 小时的旧目录，避免删掉并发更新正在使用的工作目录；
/// 目前仅 Windows 托盘启动时调用，非 Windows 保留共享实现避免死代码告警。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn cleanup_temp_later() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(4));
        // 上次更新若把旧映像改名挪开却没删掉（当时还在占用），到这里它已退出，可以清掉
        #[cfg(windows)]
        crate::update::install_win::sweep_app_leftovers();
        let root = std::env::temp_dir().join("rust-fancyzones-update");
        let own_prefix = format!("work-{}-", std::process::id());
        let Ok(entries) = std::fs::read_dir(&root) else {
            return;
        };
        let now = std::time::SystemTime::now();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("work-") || name.starts_with(&own_prefix) {
                continue;
            }
            let expired = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .map(|age| age >= std::time::Duration::from_secs(24 * 60 * 60))
                .unwrap_or(false);
            if expired {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    });
}
