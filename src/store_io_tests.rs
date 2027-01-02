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

#[test]
fn write_lock_is_reentrant_within_same_thread() {
    let dir = temp_dir("reentrant");
    let file = dir.join("settings.json");
    // 同线程三层嵌套（with_write_lock → with_write_lock → write_verified → replace_verified）不死锁
    with_write_lock(|| {
        with_write_lock(|| write_verified(&file, "{\"v\":1}").unwrap()).unwrap();
    })
    .unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "{\"v\":1}");
    // 外层持有期间子线程必须被挡住；外层退出后子线程才能进入
    let (tx, rx) = std::sync::mpsc::channel();
    let file2 = file.clone();
    let mut child = None;
    with_write_lock(|| {
        child = Some(std::thread::spawn(move || {
            let ok = with_write_lock(|| replace_verified(&file2, "{\"v\":2}")).is_ok();
            let _ = tx.send(ok);
        }));
        std::thread::sleep(std::time::Duration::from_millis(80));
        assert!(rx
            .recv_timeout(std::time::Duration::from_millis(40))
            .is_err());
    })
    .unwrap();
    // 释放后子线程必须能进入。预算是「证明不死锁」的上限，不是性能阈值：持锁期间有
    // stage + sync_all + copy + 回读四段 IO，重载机器上单个持锁线程就能耗掉几秒。
    assert!(rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .expect("锁释放后子线程仍未进入：写互斥量被长时间霸占"));
    child.unwrap().join().unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "{\"v\":2}");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn write_verified_takes_backup_under_the_same_lock() {
    let dir = temp_dir("bak-lock");
    let file = dir.join("settings.json");
    replace_verified(&file, "{\"v\":\"A1\"}").unwrap();
    // 线程 A 先持锁（握手中后再放行 B），持锁期间 sleep 后才做「备份 + 覆盖」
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let file_a = file.clone();
    let a = std::thread::spawn(move || {
        with_write_lock(|| {
            let _ = ready_tx.send(());
            std::thread::sleep(std::time::Duration::from_millis(150));
            write_verified(&file_a, "{\"v\":\"A2\"}").unwrap();
        })
        .unwrap();
    });
    ready_rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let file_b = file.clone();
    let b = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(10));
        write_verified(&file_b, "{\"v\":\"B1\"}").unwrap();
    });
    a.join().unwrap();
    b.join().unwrap();
    // B 只能在 A 完全退出后进入：`.bak` 是 A2（A 写入后、B 覆盖前），目标是 B1
    assert_eq!(fs::read_to_string(&file).unwrap(), "{\"v\":\"B1\"}");
    assert_eq!(
        fs::read_to_string(backup_path(&file)).unwrap(),
        "{\"v\":\"A2\"}"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn replace_verified_keeps_public_signature_on_nested_call() {
    let dir = temp_dir("nested-depth");
    let file = dir.join("settings.json");
    // write_verified 内部嵌套 replace_verified 后深度必须归零：两个线程各写 5 轮都能完成
    let (tx, rx) = std::sync::mpsc::channel();
    let mut handles = Vec::new();
    for i in 0..2 {
        let file = file.clone();
        let tx = tx.clone();
        handles.push(std::thread::spawn(move || {
            for round in 0..5 {
                write_verified(&file, &format!("{{\"t\":{i},\"r\":{round}}}")).unwrap();
            }
            let _ = tx.send(());
        }));
    }
    // 同上：多线程抢同一把锁 + 每轮四段 IO，给足预算，只用来证明嵌套深度会归零（不死锁）
    for _ in 0..2 {
        rx.recv_timeout(std::time::Duration::from_secs(120))
            .expect("嵌套写后另一线程应能取得写锁");
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn export_to_backup_is_written_under_lock() {
    let dir = temp_dir("export-lock");
    let cfg = dir.join("config");
    fs::create_dir_all(&cfg).unwrap();
    fs::write(cfg.join("settings.json"), "{\"a\":1}").unwrap();
    let dest = dir.join("out.json");
    fs::write(&dest, "{\"old\":true}").unwrap();
    // 外层已持锁时 export_to 走线程内重入分支仍成功，`.bak` 是覆盖前内容
    crate::store::with_write_lock(|| crate::backup_export::export_to(&cfg, &dest, "2.0.121"))
        .unwrap()
        .unwrap();
    assert_eq!(
        fs::read_to_string(backup_path(&dest)).unwrap(),
        "{\"old\":true}"
    );
    // 写失败时回滚到覆盖前内容
    let before = fs::read_to_string(&dest).unwrap();
    let blocked = dir.join("blocked.tmp");
    fs::create_dir_all(&blocked).unwrap();
    force_next_tmp(Some(blocked));
    assert!(crate::backup_export::export_to(&cfg, &dest, "2.0.122").is_err());
    force_next_tmp(None);
    assert_eq!(fs::read_to_string(&dest).unwrap(), before);
    let _ = fs::remove_dir_all(dir);
}
