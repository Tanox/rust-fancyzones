//! 滚轮布局切换纯逻辑单测（候选列表、去重与下一个布局选择）。

use super::*;

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|v| v.to_string()).collect()
}

#[test]
fn cycle_ids_prefer_hotkey_order_and_filter_custom() {
    let custom = s(&["C", "A", "B"]);
    // hotkeys 顺序打乱、含非自定义布局 "X"；应按热键顺序排并过滤掉 X
    let hotkeys = vec![
        (2, "A".to_string()),
        (1, "X".to_string()),
        (3, "B".to_string()),
    ];
    assert_eq!(cycle_ids(&hotkeys, custom), s(&["A", "B"]));
}

#[test]
fn cycle_ids_fall_back_to_all_custom_layouts_when_fewer_than_two_hotkeys() {
    let custom = s(&["C", "A", "B"]);
    let hotkeys = vec![(1, "B".to_string())];
    assert_eq!(cycle_ids(&hotkeys, custom.clone()), s(&["C", "A", "B"]));
    // 自定义布局不足 2 个：无法轮转
    let single = s(&["A"]);
    assert_eq!(cycle_ids(&[], single.clone()), single);
}

#[test]
fn pick_next_wraps_forward_and_backward() {
    let ids = s(&["A", "B", "C"]);
    assert_eq!(pick_next(&ids, Some("A"), false).as_deref(), Some("B"));
    assert_eq!(pick_next(&ids, Some("C"), false).as_deref(), Some("A"));
    assert_eq!(pick_next(&ids, Some("A"), true).as_deref(), Some("C"));
    assert_eq!(pick_next(&ids, Some("B"), true).as_deref(), Some("A"));
}

#[test]
fn pick_next_handles_unknown_and_insufficient_candidates() {
    let ids = s(&["A", "B", "C"]);
    // 当前布局不在候选列表中：正向取首个、反向取末尾
    assert_eq!(pick_next(&ids, Some("Z"), false).as_deref(), Some("A"));
    assert_eq!(pick_next(&ids, Some("Z"), true).as_deref(), Some("C"));
    assert_eq!(pick_next(&ids, None, false).as_deref(), Some("A"));
    // 大小写不敏感匹配当前布局
    assert_eq!(pick_next(&ids, Some("a"), false).as_deref(), Some("B"));
    // 少于 2 个候选：不切换
    assert_eq!(pick_next(&s(&["A"]), Some("A"), false), None);
    assert_eq!(pick_next(&[], None, false), None);
}
