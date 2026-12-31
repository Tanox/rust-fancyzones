//! `find_mouse_hook.rs` 的单测：无目标窗口时投递为空操作（不 panic），坐标打包往返正确。

use super::*;

#[test]
fn post_trigger_without_target_is_noop() {
    TARGET.clear();
    post_trigger();
    assert!(TARGET.get_unchecked().is_none());
}

#[test]
fn cursor_tracking_latches_and_clears_without_target() {
    TARGET.clear();
    // 未跟踪时不暴露坐标（也不投递跟随消息）
    set_tracking(false);
    assert_eq!(cursor_point(), None);
    post_cursor();
    assert!(
        !PENDING.load(Ordering::Relaxed),
        "无目标时不能留下待处理标记"
    );
    // 跟踪中：坐标打包往返（含负坐标），取走后清待处理标记
    set_tracking(true);
    latch_point(120, -40);
    assert_eq!(cursor_point(), Some((120, -40)));
    PENDING.store(true, Ordering::Relaxed);
    assert_eq!(take_cursor_point(), Some((120, -40)));
    assert!(!PENDING.load(Ordering::Relaxed));
    // 关闭跟踪后坐标不再有效，取走返回空
    set_tracking(false);
    assert_eq!(cursor_point(), None);
    assert_eq!(take_cursor_point(), None);
}
