use std::path::PathBuf;

use super::{apply, payload_files, replace_file, revert};

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn cleanup(&self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn fixture(tag: &str) -> Fixture {
    let id = format!("{tag}-{}-{}", std::process::id(), stamp());
    let root = std::env::temp_dir().join(format!("fz-overwrite-{id}"));
    for dir in ["app", "payload", "backup", "empty"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(root.join("app/rust-fancyzones.exe"), b"tray v1").unwrap();
    std::fs::write(root.join("app/LICENSE"), b"old license").unwrap();
    std::fs::write(root.join("app/keep.txt"), b"user file").unwrap();
    std::fs::write(root.join("payload/rust-fancyzones.exe"), b"tray v2").unwrap();
    std::fs::write(root.join("payload/LICENSE"), b"new license").unwrap();
    Fixture { root }
}

/// 覆盖安装把新版文件写进安装目录，旧目录里其它文件保持原样。
#[test]
fn overwrite_replaces_installed_files_in_place() {
    let f = fixture("apply");
    let (app, payload, backup) = (f.path("app"), f.path("payload"), f.path("backup"));
    let count = apply(&app, &payload, &backup).unwrap();
    assert_eq!(count, 2);
    assert_eq!(std::fs::read(app.join("LICENSE")).unwrap(), b"new license");
    assert_eq!(
        std::fs::read(app.join("rust-fancyzones.exe")).unwrap(),
        b"tray v2"
    );
    assert_eq!(std::fs::read(app.join("keep.txt")).unwrap(), b"user file");
    assert_eq!(
        std::fs::read(backup.join("LICENSE")).unwrap(),
        b"old license"
    );
    // 同名临时文件不残留
    assert!(!app.join("LICENSE.fznew").exists());
    f.cleanup();
}

/// 按备份回滚后安装目录恢复旧内容。
#[test]
fn revert_restores_old_files() {
    let f = fixture("revert");
    let (app, payload, backup) = (f.path("app"), f.path("payload"), f.path("backup"));
    apply(&app, &payload, &backup).unwrap();
    // 载荷里新增的文件在回滚时必须删掉
    std::fs::write(payload.join("extra.txt"), b"new file").unwrap();
    std::fs::write(app.join("extra.txt"), b"new file").unwrap();
    std::fs::write(app.join("LICENSE"), b"broken").unwrap();

    revert(&app, &payload, &backup).unwrap();
    assert_eq!(std::fs::read(app.join("LICENSE")).unwrap(), b"old license");
    assert_eq!(
        std::fs::read(app.join("rust-fancyzones.exe")).unwrap(),
        b"tray v1"
    );
    assert!(!app.join("extra.txt").exists());
    assert!(app.join("keep.txt").is_file());
    f.cleanup();
}

/// 相对路径收集：递归、排序、不含根。
#[test]
fn payload_files_are_sorted_and_relative() {
    let f = fixture("files");
    let payload = f.path("payload");
    std::fs::create_dir_all(payload.join("docs")).unwrap();
    std::fs::write(payload.join("docs/a.txt"), b"a").unwrap();
    std::fs::write(payload.join("b.txt"), b"b").unwrap();
    let files = payload_files(&payload).unwrap();
    assert!(files.contains(&PathBuf::from("rust-fancyzones.exe")));
    assert!(files.contains(&PathBuf::from("docs").join("a.txt")));
    let mut sorted = files.clone();
    sorted.sort();
    assert_eq!(files, sorted);
    f.cleanup();
}

/// 空载荷直接拒绝，避免把安装目录清空。
#[test]
fn overwrite_rejects_empty_payload() {
    let f = fixture("empty");
    let err = apply(&f.path("app"), &f.path("empty"), &f.path("backup")).unwrap_err();
    assert!(err.contains("更新包为空"), "err={err}");
    assert!(f.path("app/rust-fancyzones.exe").is_file());
    f.cleanup();
}

/// 回滚时某个文件还原不了必须如实报错，不能悄悄当成回滚成功。
#[test]
fn revert_reports_incomplete_rollback() {
    let f = fixture("revert-fail");
    let (app, payload, backup) = (f.path("app"), f.path("payload"), f.path("backup"));
    apply(&app, &payload, &backup).unwrap();
    // 把 app/LICENSE 换成同名目录，还原时 copy 必然失败
    std::fs::remove_file(app.join("LICENSE")).unwrap();
    std::fs::create_dir_all(app.join("LICENSE")).unwrap();

    let err = revert(&app, &payload, &backup).unwrap_err();
    assert!(err.contains("回滚不完整"), "err={err}");
    assert!(err.contains("LICENSE"), "err={err}");
    f.cleanup();
}

/// 目标 exe 正在运行（映像被占用、改名覆盖会被拒）时仍要能覆盖：
/// 先把旧文件改名挪到 `.fzold`，再把新文件放到原位置，目标路径上必须是新内容。
#[test]
fn replace_file_displaces_running_image() {
    let f = fixture("running");
    let app = f.path("app");
    let comspec =
        std::env::var("ComSpec").unwrap_or_else(|_| r"C:\Windows\System32\cmd.exe".to_string());
    let live = app.join("live.exe");
    std::fs::copy(comspec, &live).unwrap();
    let mut child = std::process::Command::new(&live)
        .args(["/c", "ping -n 20 127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("启动被占用的 exe");
    // 命令行已返回说明映像已映射，此时该文件既不能删也不能被覆盖
    std::thread::sleep(std::time::Duration::from_millis(300));

    std::fs::write(app.join("new.exe"), b"new body").unwrap();
    replace_file(&app.join("new.exe"), &live).expect("运行中的 exe 也应能覆盖");

    assert_eq!(std::fs::read(&live).unwrap(), b"new body");
    assert!(!app.join("live.exe.fznew").exists());
    let _ = child.kill();
    let _ = child.wait();
    // 旧映像退出后挪开的副本可以删；删不掉也由启动 sweep 兜底
    let _ = std::fs::remove_file(app.join("live.exe.fzold"));
    f.cleanup();
}

/// 覆盖顺序里目标不是 exe 的普通文件同样走「先写 `.fznew` 再改名」，成功后不残留中间文件。
#[test]
fn replace_file_leaves_no_temp_for_normal_target() {
    let f = fixture("normal");
    let app = f.path("app");
    std::fs::write(app.join("src.txt"), b"payload").unwrap();
    replace_file(&app.join("src.txt"), &app.join("dst.txt")).unwrap();
    assert_eq!(std::fs::read(app.join("dst.txt")).unwrap(), b"payload");
    assert!(!app.join("dst.txt.fznew").exists());
    assert!(!app.join("dst.txt.fzold").exists());
    f.cleanup();
}
