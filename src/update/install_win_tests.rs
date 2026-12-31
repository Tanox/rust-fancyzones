use std::path::PathBuf;

use crate::platform::{canonical_clean, same_path};

use super::*;

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

struct Fixture {
    app_dir: PathBuf,
    workdir: PathBuf,
}

impl Fixture {
    fn cleanup(&self) {
        if let Some(parent) = self.app_dir.parent() {
            let _ = std::fs::remove_dir_all(parent);
        }
        let _ = std::fs::remove_dir_all(&self.workdir);
        // 共享临时根仅在本测试目录移除后为空时才会被删掉，不影响并发测试
        let _ = std::fs::remove_dir(std::env::temp_dir().join("rust-fancyzones-update"));
    }
}

fn fixture(tag: &str) -> Fixture {
    let id = format!("{tag}-{}-{}", std::process::id(), stamp());
    let app_dir = std::env::temp_dir()
        .join(format!("fz-helper-{id}"))
        .join("app");
    std::fs::create_dir_all(&app_dir).unwrap();
    std::fs::write(app_dir.join("rust-fancyzones.exe"), b"tray").unwrap();
    let root = std::env::temp_dir().join("rust-fancyzones-update");
    std::fs::create_dir_all(&root).unwrap();
    let workdir = root.join(format!("work-1234-{id}"));
    let payload = workdir.join("payload");
    std::fs::create_dir_all(&payload).unwrap();
    std::fs::write(payload.join("rust-fancyzones.exe"), b"tray").unwrap();
    Fixture { app_dir, workdir }
}

fn args_for(f: &Fixture) -> Vec<String> {
    vec![
        "rust-fancyzones.exe".into(),
        "1234".into(),
        f.app_dir.to_string_lossy().into_owned(),
        f.workdir.join("payload").to_string_lossy().into_owned(),
        f.workdir.to_string_lossy().into_owned(),
    ]
}

#[test]
fn helper_args_are_validated() {
    let f = fixture("args");
    let args = args_for(&f);
    let parsed = parse_helper_args(&args).unwrap();
    assert_eq!(parsed.old_pid, 1234);
    assert!(
        same_path(
            &parsed.new_dir,
            &canonical_clean(&f.workdir.join("payload"))
        ),
        "parsed={:?}",
        parsed.new_dir
    );

    assert!(parse_helper_args(&args[..4]).is_err());
    let mut bad_pid = args.clone();
    bad_pid[1] = "0".into();
    assert!(parse_helper_args(&bad_pid).is_err());
    let mut bad_pid_text = args.clone();
    bad_pid_text[1] = "abc".into();
    assert!(parse_helper_args(&bad_pid_text).is_err());

    f.cleanup();
}

#[test]
fn helper_args_reject_foreign_payload_paths() {
    let f = fixture("payload");
    let args = args_for(&f);

    // 新版目录必须是工作目录下的 payload，其它同级目录一律拒绝
    let other = f.workdir.join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("rust-fancyzones.exe"), b"tray").unwrap();
    let mut wrong_new = args.clone();
    wrong_new[3] = other.to_string_lossy().into_owned();
    assert!(parse_helper_args(&wrong_new).is_err());

    // payload 缺少 exe 时拒绝
    let exe = f.workdir.join("payload").join("rust-fancyzones.exe");
    std::fs::remove_file(&exe).unwrap();
    assert!(parse_helper_args(&args).is_err());
    std::fs::write(&exe, b"tray").unwrap();

    f.cleanup();
}

#[test]
fn helper_args_bind_workdir_to_old_pid() {
    let f = fixture("bind");
    let args = args_for(&f);
    let root = std::env::temp_dir().join("rust-fancyzones-update");

    // 工作目录名必须带 work-<pid>- 前缀
    let wrong_work = root.join(format!("work-9999-{}", std::process::id()));
    std::fs::create_dir_all(wrong_work.join("payload")).unwrap();
    std::fs::write(
        wrong_work.join("payload").join("rust-fancyzones.exe"),
        b"tray",
    )
    .unwrap();
    let mut wrong_work_args = args.clone();
    wrong_work_args[3] = wrong_work.join("payload").to_string_lossy().into_owned();
    wrong_work_args[4] = wrong_work.to_string_lossy().into_owned();
    assert!(parse_helper_args(&wrong_work_args).is_err());

    // 工作目录必须直接位于临时根下（嵌套目录 / 临时根本身被拒绝）
    let nested = f.workdir.join("nested");
    std::fs::create_dir_all(nested.join("payload")).unwrap();
    std::fs::write(nested.join("payload").join("rust-fancyzones.exe"), b"tray").unwrap();
    let mut nested_args = args.clone();
    nested_args[3] = nested.join("payload").to_string_lossy().into_owned();
    nested_args[4] = nested.to_string_lossy().into_owned();
    assert!(parse_helper_args(&nested_args).is_err());
    let mut root_args = args.clone();
    root_args[4] = root.to_string_lossy().into_owned();
    assert!(parse_helper_args(&root_args).is_err());

    let _ = std::fs::remove_dir_all(&wrong_work);
    f.cleanup();
}
