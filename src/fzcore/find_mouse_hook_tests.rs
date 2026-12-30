//! `find_mouse_hook.rs` 的单测：无目标窗口时投递为空操作（不 panic）。

use super::*;

#[test]
fn post_trigger_without_target_is_noop() {
    TARGET.clear();
    post_trigger();
    assert!(TARGET.get_unchecked().is_none());
}
