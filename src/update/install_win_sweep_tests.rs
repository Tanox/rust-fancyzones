use std::path::PathBuf;

use super::sweep;

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn root(tag: &str) -> PathBuf {
    let id = format!("{tag}-{}-{}", std::process::id(), stamp());
    let dir = std::env::temp_dir().join(format!("fz-sweep-{id}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// 只清 `.fznew` / `.fzold*`，用户自己的文件和正常产物一律不动。
#[test]
fn sweep_removes_update_leftovers_only() {
    let dir = root("keep");
    for name in [
        "rust-fancyzones.exe",
        "LICENSE",
        "rust-fancyzones.exe.fznew",
        "rust-fancyzones.exe.fzold",
        "rust-fancyzones.exe.fzold-123-0",
    ] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    assert_eq!(sweep(&dir), 3);
    assert!(dir.join("rust-fancyzones.exe").is_file());
    assert!(dir.join("LICENSE").is_file());
    assert!(!dir.join("rust-fancyzones.exe.fznew").exists());
    assert!(!dir.join("rust-fancyzones.exe.fzold").exists());
    assert!(!dir.join("rust-fancyzones.exe.fzold-123-0").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// 目录不存在时返回 0，不报错（启动清理不该因为路径缺失打断流程）。
#[test]
fn sweep_on_missing_dir_is_noop() {
    let missing = std::env::temp_dir().join("fz-sweep-does-not-exist");
    assert_eq!(sweep(&missing), 0);
}
