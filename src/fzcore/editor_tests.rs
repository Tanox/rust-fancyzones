//! `fzcore/editor.rs` 的单测：参数文件写→读往返、无本体窗口时请求返回 false、请求回执 1/0。

use std::path::{Path, PathBuf};

use crate::platform;

use super::*;

/// 临时配置目录（进程号 + 纳秒唯一），测试结束清理。
fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "fz-editor-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// 在隔离配置目录下执行闭包（串行化环境变量读写），结束后恢复原值。
fn with_config_dir<T>(dir: &Path, f: impl FnOnce() -> T) -> T {
    let _guard = platform::CONFIG_ENV_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let previous = std::env::var("RUST_FANCYZONES_CONFIG_DIR").ok();
    std::env::set_var("RUST_FANCYZONES_CONFIG_DIR", dir);
    let out = f();
    match previous {
        Some(value) => std::env::set_var("RUST_FANCYZONES_CONFIG_DIR", value),
        None => std::env::remove_var("RUST_FANCYZONES_CONFIG_DIR"),
    }
    out
}

#[test]
fn save_parameters_roundtrips_via_load_target_in() {
    let dir = temp_dir("roundtrip");
    with_config_dir(&dir, || {
        // 状态可能已被其它用例初始化；此处只读设置，不写真实配置
        let _ = crate::fzcore::state::with(|_| {});
        save_parameters().expect("写编辑器参数失败");
        let file = dir.join("editor-parameters.json");
        assert!(file.exists(), "未写出参数文件");
        if crate::fzcore::monitor::all().is_empty() {
            return; // 无显示器的无头环境：无目标显示器可断言
        }
        let target = crate::editor_params::load_target_in(&dir);
        assert_ne!(target.label, "—", "参数文件未被识别：{target:?}");
        assert!(target.work_w > 0 && target.work_h > 0, "{target:?}");
        let raw = std::fs::read_to_string(&file).unwrap();
        assert!(raw.contains("\"monitors\""), "{raw}");
    });
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn request_without_core_window_returns_false() {
    // 用不存在的窗口类名（不触碰本机真在运行的本体），必须立即返回 false 且不 panic
    assert!(!request_params_to("rust-fancyzones-test-missing-window", 0));
}

#[test]
fn params_request_handler_returns_one_or_zero() {
    let dir = temp_dir("handler");
    let ok = with_config_dir(&dir, || {
        let _ = crate::fzcore::state::with(|_| {});
        on_params_request()
    });
    assert_eq!(ok.0, 1, "写参数成功时应回执 1");
    assert!(dir.join("editor-parameters.json").exists());
    // 配置目录位置被普通文件占用：创建目录失败 → 回执 0
    let blocked = dir.join("blocked");
    std::fs::write(&blocked, "x").unwrap();
    let failed = with_config_dir(&blocked, on_params_request);
    assert_eq!(failed.0, 0, "写参数失败时应回执 0");
    let _ = std::fs::remove_dir_all(&dir);
}
