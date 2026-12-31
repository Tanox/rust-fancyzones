//! `tray_wnd.rs` 的模态延后位单测：更新结果消息不得被模态守卫吞掉。

use super::{update_defer_bit, DEFERRED_UPDATES, DEFER_APPLIED, DEFER_CHECKED};
use std::sync::atomic::Ordering;

#[test]
fn update_result_messages_map_to_distinct_defer_bits() {
    assert_eq!(
        update_defer_bit(crate::update_ui::WM_UPDATE_CHECKED),
        DEFER_CHECKED
    );
    assert_eq!(
        update_defer_bit(crate::update_ui::WM_UPDATE_APPLIED),
        DEFER_APPLIED
    );
    assert_eq!(update_defer_bit(super::super::WM_TRAY), 0);
    assert_eq!(update_defer_bit(super::WM_OPEN_SETTINGS), 0);
    assert_eq!(
        update_defer_bit(crate::update_ui::WM_UPDATE_CHECKED)
            & update_defer_bit(crate::update_ui::WM_UPDATE_APPLIED),
        0
    );
}

#[test]
fn defer_mask_accumulates_and_clears_atomically() {
    let prev = DEFERRED_UPDATES.swap(0, Ordering::SeqCst);
    DEFERRED_UPDATES.fetch_or(DEFER_CHECKED, Ordering::SeqCst);
    DEFERRED_UPDATES.fetch_or(DEFER_APPLIED, Ordering::SeqCst);
    assert_eq!(
        DEFERRED_UPDATES.swap(0, Ordering::SeqCst),
        DEFER_CHECKED | DEFER_APPLIED
    );
    assert_eq!(DEFERRED_UPDATES.load(Ordering::SeqCst), 0);
    DEFERRED_UPDATES.store(prev, Ordering::SeqCst);
}
