//! `watch_event.rs` 的单测：消息号互异、等待结果分类、停止幂等与监听线程单实例。

use super::*;

/// 串行化会改写进程级状态（`THREAD`/`STOP`/`HOST`/配置目录环境变量）的用例。
fn state_lock() -> std::sync::MutexGuard<'static, ()> {
    crate::platform::CONFIG_ENV_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn config_message_does_not_collide_with_other_host_messages() {
    assert_ne!(
        WM_APP_CONFIG_CHANGED,
        crate::fzcore::keyboard::WM_APP_KB_KEY
    );
    assert_ne!(
        WM_APP_CONFIG_CHANGED,
        crate::fzcore::drag::WM_APP_DRAG_MOUSE
    );
    assert_ne!(
        WM_APP_CONFIG_CHANGED,
        crate::fzcore::new_window::WM_APP_NEW_WINDOW
    );
}

#[test]
fn wait_outcome_classifies_signaled_timeout_and_failure() {
    assert_eq!(classify_wait(WAIT_OBJECT_0.0), WaitOutcome::Signaled);
    assert_eq!(classify_wait(WAIT_TIMEOUT.0), WaitOutcome::Timeout);
    assert_eq!(
        classify_wait(WAIT_FAILED.0),
        WaitOutcome::Failed(WAIT_FAILED.0)
    );
}

#[test]
fn stop_signal_is_idempotent_and_notify_host_ignores_zero() {
    let _guard = state_lock();
    notify_host(None);
    stop_events();
    stop_events();
    assert!(STOP.load(Ordering::Acquire));
    // 恢复初值，避免影响同进程内其它测试启动监听
    STOP.store(false, Ordering::Release);
}

#[test]
fn watch_events_start_is_single_instance_and_stop_joins() {
    let _guard = state_lock();
    // 隔离到临时配置目录：不依赖真实配置目录是否存在，也不碰真实配置
    let dir = std::env::temp_dir().join(format!(
        "fz-watch-event-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let previous = std::env::var("RUST_FANCYZONES_CONFIG_DIR").ok();
    std::env::set_var("RUST_FANCYZONES_CONFIG_DIR", &dir);
    // 无效宿主窗口：监听线程照常等待目录事件，但不会真的投递成功（只写诊断日志）
    let fake = HWND(std::ptr::dangling_mut::<std::ffi::c_void>());
    start_events(fake);
    let first = THREAD
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|h| h.thread().id());
    assert!(first.is_some(), "配置目录事件监听线程未启动");
    start_events(fake);
    let second = THREAD
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|h| h.thread().id());
    assert_eq!(first, second, "重复启动不得新建监听线程");
    assert_eq!(HOST.get_unchecked().map(|h| h.0 as isize), Some(1));
    let started = std::time::Instant::now();
    stop_events();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "停止监听耗时过长：{:?}",
        started.elapsed()
    );
    assert!(THREAD.lock().unwrap_or_else(|e| e.into_inner()).is_none());
    assert!(HOST.get_unchecked().is_none());
    // 恢复环境变量与进程级状态，避免影响其它测试
    match previous {
        Some(value) => std::env::set_var("RUST_FANCYZONES_CONFIG_DIR", value),
        None => std::env::remove_var("RUST_FANCYZONES_CONFIG_DIR"),
    }
    STOP.store(false, Ordering::Release);
    let _ = std::fs::remove_dir_all(&dir);
}
