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
    parent: PathBuf,
    workdir: PathBuf,
}

impl Fixture {
    fn cleanup(&self) {
        let _ = std::fs::remove_dir_all(&self.parent);
        let _ = std::fs::remove_dir_all(&self.workdir);
        // 共享临时根仅在本测试目录移除后为空时才会被删掉，不影响并发测试
        let _ = std::fs::remove_dir(std::env::temp_dir().join("rust-fancyzones-update"));
    }
}

fn fixture(tag: &str) -> Fixture {
    let id = format!("{tag}-{}-{}", std::process::id(), stamp());
    let parent = std::env::temp_dir().join(format!("fz-helper-{id}"));
    let new_dir = parent.join(".rust-fancyzones-new-1234");
    let app_dir = parent.join("app");
    std::fs::create_dir_all(&new_dir).unwrap();
    std::fs::create_dir_all(&app_dir).unwrap();
    std::fs::write(new_dir.join("rust-fancyzones.exe"), b"tray").unwrap();
    std::fs::write(new_dir.join("rust-rust-fancyzones-core.exe"), b"core").unwrap();
    std::fs::write(app_dir.join("rust-rust-fancyzones-core.exe"), b"core").unwrap();
    let root = std::env::temp_dir().join("rust-fancyzones-update");
    std::fs::create_dir_all(&root).unwrap();
    let workdir = root.join(format!("work-1234-{id}"));
    std::fs::create_dir_all(&workdir).unwrap();
    Fixture { parent, workdir }
}

fn args_for(f: &Fixture) -> Vec<String> {
    vec![
        "rust-fancyzones.exe".into(),
        "1234".into(),
        f.parent.join("app").to_string_lossy().into_owned(),
        f.parent
            .join(".rust-fancyzones-new-1234")
            .to_string_lossy()
            .into_owned(),
        f.workdir.to_string_lossy().into_owned(),
    ]
}

#[test]
fn helper_args_are_validated() {
    let f = fixture("args");
    let args = args_for(&f);
    let parsed = parse_helper_args(&args).unwrap();
    assert_eq!(parsed.old_pid, 1234);
    let expected_new = f.parent.join(".rust-fancyzones-new-1234");
    assert!(
        same_path(&parsed.new_dir, &canonical_clean(&expected_new)),
        "parsed={:?} expected={:?}",
        parsed.new_dir,
        expected_new
    );

    assert!(parse_helper_args(&args[..4]).is_err());
    let mut bad_pid = args.clone();
    bad_pid[1] = "0".into();
    assert!(parse_helper_args(&bad_pid).is_err());
    let mut bad_pid_text = args.clone();
    bad_pid_text[1] = "abc".into();
    assert!(parse_helper_args(&bad_pid_text).is_err());

    let mut missing_new = args.clone();
    missing_new[3] = f
        .parent
        .join("missing/.rust-fancyzones-new-1234")
        .to_string_lossy()
        .into_owned();
    assert!(parse_helper_args(&missing_new).is_err());

    let mut outside = args.clone();
    outside[4] = std::env::temp_dir().to_string_lossy().into_owned();
    assert!(parse_helper_args(&outside).is_err());

    f.cleanup();
}

#[test]
fn helper_args_bind_names_to_old_pid() {
    let f = fixture("bind");
    let args = args_for(&f);
    // 新目录名必须与旧 PID 绑定：复制到其它名字的目录应被拒绝
    let other_new = f.parent.join("other-new");
    std::fs::create_dir_all(&other_new).unwrap();
    std::fs::write(other_new.join("rust-fancyzones.exe"), b"tray").unwrap();
    std::fs::write(other_new.join("rust-rust-fancyzones-core.exe"), b"core").unwrap();
    let mut wrong_new = args.clone();
    wrong_new[3] = other_new.to_string_lossy().into_owned();
    assert!(parse_helper_args(&wrong_new).is_err());

    // 工作目录名必须带 work-<pid>- 前缀
    let root = std::env::temp_dir().join("rust-fancyzones-update");
    let wrong_work = root.join(format!("work-9999-{}", std::process::id()));
    std::fs::create_dir_all(&wrong_work).unwrap();
    let mut wrong_work_args = args.clone();
    wrong_work_args[4] = wrong_work.to_string_lossy().into_owned();
    assert!(parse_helper_args(&wrong_work_args).is_err());

    // 工作目录必须直接位于临时根下（嵌套目录 / 临时根本身被拒绝）
    let nested = f.workdir.join("nested");
    std::fs::create_dir_all(&nested).unwrap();
    let mut nested_args = args.clone();
    nested_args[4] = nested.to_string_lossy().into_owned();
    assert!(parse_helper_args(&nested_args).is_err());
    let mut root_args = args.clone();
    root_args[4] = root.to_string_lossy().into_owned();
    assert!(parse_helper_args(&root_args).is_err());

    let _ = std::fs::remove_dir_all(&other_new);
    let _ = std::fs::remove_dir_all(&wrong_work);
    f.cleanup();
}
