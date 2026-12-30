//! `find_mouse_win.rs` 的单测：窗口类注册幂等（重复调用不把已注册当失败）。

use super::*;

#[test]
fn ensure_class_is_idempotent_after_first_call() {
    // 第一次真正 RegisterClassW，第二次走双检缓存；两次都应为 true
    assert!(ensure_class());
    assert!(ensure_class());
    assert!(CLASS_READY.load(Ordering::Acquire));
}
