//! 整数输入纠正规则的纯函数单测。

use super::*;

/// 合法输入原样通过，不写回、不置脏。
#[test]
fn in_range_value_passes_through() {
    let fix = interpret(" 42 ", 1, 100, 7);
    assert_eq!(fix.value, 42);
    assert_eq!(fix.issue, None);
}

/// 空输入保留原值（默认值），标为 `Empty`。
#[test]
fn empty_text_keeps_current() {
    let fix = interpret("   ", 1, 100, 9);
    assert_eq!(fix.value, 9);
    assert_eq!(fix.issue, Some(Issue::Empty));
}

/// 非数字保留原值，标为 `NotNumber`。
#[test]
fn garbage_text_keeps_current() {
    let fix = interpret("12abc", 1, 100, 5);
    assert_eq!(fix.value, 5);
    assert_eq!(fix.issue, Some(Issue::NotNumber));
}

/// 越界按最近的边界收，方向分别记 `Low` / `High`。
#[test]
fn out_of_range_clamps_to_edge() {
    let low = interpret("0", 2, 30, 5);
    assert_eq!(low.value, 2);
    assert_eq!(low.issue, Some(Issue::Low));
    let high = interpret("99", 2, 30, 5);
    assert_eq!(high.value, 30);
    assert_eq!(high.issue, Some(Issue::High));
}
