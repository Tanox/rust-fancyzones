//! `find_mouse.rs` 的单测：消息号与计时器 id 不与其它模块冲突。

use super::*;

#[test]
fn message_and_timer_ids_do_not_collide() {
    // 与主窗口既有消息号/计时器 id 互不相同，避免动画消息被别的分支吃掉
    assert_ne!(WM_APP_FIND_MOUSE, super::super::keyboard::WM_APP_KB_KEY);
    assert_ne!(WM_APP_FIND_MOUSE, super::super::drag::WM_APP_DRAG_MOUSE);
    assert_ne!(
        WM_APP_FIND_MOUSE,
        super::super::new_window::WM_APP_NEW_WINDOW
    );
    assert_ne!(WM_APP_FIND_MOUSE_CURSOR, WM_APP_FIND_MOUSE);
    assert_ne!(
        WM_APP_FIND_MOUSE_CURSOR,
        crate::wm_app_ids::core::WM_APP_EDITOR_PARAMS
    );
    assert_ne!(TIMER_FIND_MOUSE, super::super::flash::TIMER_FLASH);
    assert_ne!(TIMER_FIND_MOUSE, 1usize);
}
