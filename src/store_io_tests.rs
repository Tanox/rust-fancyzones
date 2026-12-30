//! 原子写层测试：唯一临时文件、写互斥释放与并发写一致性。

use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("fz-io-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn temp_paths_are_unique_across_calls() {
    let file = Path::new("config/settings.json");
    let a = temp_path(file);
    let b = temp_path(file);
    assert_ne!(a, b);
    assert!(a
        .to_string_lossy()
        .contains(&std::process::id().to_string()));
    assert!(a.to_string_lossy().ends_with(".tmp"));
}

#[test]
fn write_lock_is_released_on_failure_and_no_nested_deadlock() {
    let dir = temp_dir("lock");
    let file = dir.join("settings.json");
    replace_verified(&file, "{\"v\":1}").unwrap();
    // 注入故障让 replace_verified 失败，锁必须释放，后续调用不阻塞
    force_next_tmp(Some(dir.join("blocked.tmp")));
    fs::create_dir_all(dir.join("blocked.tmp")).unwrap();
    assert!(replace_verified(&file, "{\"v\":2}").is_err());
    force_next_tmp(None);
    // write_verified 会调用 replace_verified，不应因重复加锁而死锁
    write_verified(&file, "{\"v\":3}").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "{\"v\":3}");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn concurrent_writes_leave_consistent_content() {
    let dir = temp_dir("concurrent");
    let file = dir.join("settings.json");
    let mut threads = Vec::new();
    for i in 0..4 {
        let file = file.clone();
        threads.push(std::thread::spawn(move || {
            for round in 0..8 {
                let text = format!("{{\"thread\":{i},\"round\":{round}}}");
                replace_verified(&file, &text).unwrap();
            }
        }));
    }
    for thread in threads {
        thread.join().unwrap();
    }
    let final_text = fs::read_to_string(&file).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&final_text).unwrap();
    assert!(parsed.get("thread").is_some() && parsed.get("round").is_some());
    let _ = fs::remove_dir_all(dir);
}
