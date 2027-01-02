//! `win_event_queue.rs` 的单测：合并语义、上限丢弃顺序与取空。
//! 队列是全局静态，每个用例先 `clear()`，避免互相串台。

use super::*;

#[test]
fn first_push_reports_wakeup_and_coalesces_location_change() {
    clear();
    assert!(push(EventKind::LocationChange, 1), "队列由空变非空需要唤醒");
    assert!(
        !push(EventKind::LocationChange, 1),
        "同类同窗口只覆盖，不再唤醒"
    );
    assert_eq!(drain(), vec![(EventKind::LocationChange, 1)]);
    assert!(drain().is_empty(), "取走后再取为空");
}

#[test]
fn distinct_kinds_and_windows_keep_enqueue_order() {
    clear();
    push(EventKind::MoveSizeStart, 7);
    push(EventKind::LocationChange, 8);
    push(EventKind::Destroy, 9);
    push(EventKind::Create, 10);
    assert_eq!(
        drain(),
        vec![
            (EventKind::MoveSizeStart, 7),
            (EventKind::LocationChange, 8),
            (EventKind::Destroy, 9),
            (EventKind::Create, 10),
        ]
    );
}

#[test]
fn overflow_without_location_change_drops_the_oldest_entry() {
    clear();
    for hwnd in 0..MAX_PENDING as isize {
        push(EventKind::Destroy, hwnd);
    }
    push(EventKind::LocationChange, 999);
    let events = drain();
    assert_eq!(events.len(), MAX_PENDING, "队列不超过上限");
    assert_eq!(
        events.first().copied(),
        Some((EventKind::Destroy, 1)),
        "最老一条被挤掉"
    );
    assert_eq!(
        events.last().copied(),
        Some((EventKind::LocationChange, 999))
    );
}

#[test]
fn overflow_prefers_dropping_location_change() {
    clear();
    for hwnd in 0..(MAX_PENDING as isize - 1) {
        push(EventKind::Destroy, hwnd);
    }
    push(EventKind::LocationChange, 500);
    push(EventKind::Create, 600);
    let events = drain();
    assert_eq!(events.len(), MAX_PENDING);
    assert!(
        !events.iter().any(|(k, _)| *k == EventKind::LocationChange),
        "先丢 LocationChange"
    );
    assert_eq!(events.last().copied(), Some((EventKind::Create, 600)));
}

#[test]
fn clear_empties_the_queue() {
    clear();
    push(EventKind::Foreground, 42);
    clear();
    assert!(drain().is_empty());
}
