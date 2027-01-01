//! 平台抽象层：按目标平台导出 Win32 / macOS / Linux 实现。
//!
//! 各平台模块提供同名的基础能力（控制台输出、配置目录等）。Win32 专有
//! 功能（窗口、托盘、GDI、Shell）只存在于 `windows.rs`，其他平台各自用
//! 原生 API 实现，不共享 Win32 代码。

#[cfg(windows)]
mod win_process;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use win_process::exe_name_matches;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

/// 配置目录覆盖变量 `RUST_FANCYZONES_CONFIG_DIR`：只接受非空绝对路径，
/// 相对路径会让产物写进当前工作目录，一律忽略并回落到平台默认目录。
fn env_config_dir() -> Option<std::path::PathBuf> {
    env_config_dir_from(std::env::var("RUST_FANCYZONES_CONFIG_DIR").ok())
}

fn env_config_dir_from(raw: Option<String>) -> Option<std::path::PathBuf> {
    let dir = raw?;
    let dir = dir.trim();
    if dir.is_empty() {
        return None;
    }
    let path = std::path::PathBuf::from(dir);
    path.is_absolute().then_some(path)
}

#[cfg(test)]
mod env_config_dir_tests {
    use super::env_config_dir_from;
    use std::path::PathBuf;

    #[test]
    fn only_absolute_override_is_accepted() {
        let abs = if cfg!(windows) {
            r"C:\fz-env-abs-test"
        } else {
            "/tmp/fz-env-abs-test"
        };
        assert!(env_config_dir_from(None).is_none());
        assert!(env_config_dir_from(Some("   ".into())).is_none());
        assert!(env_config_dir_from(Some(".tmp/config-test".into())).is_none());
        assert_eq!(
            env_config_dir_from(Some(format!(" {abs} "))),
            Some(PathBuf::from(abs))
        );
    }
}
