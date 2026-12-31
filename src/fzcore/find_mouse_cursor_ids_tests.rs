//! `find_mouse_cursor_ids` 的纯逻辑单测：槽位表合法性、热点编解码、隐藏判定与形状切换。

use super::*;

#[test]
fn cursor_table_lists_sixteen_distinct_standard_ids() {
    assert_eq!(CURSOR_IDS.len(), 16);
    assert_eq!(CURSOR_IDS[ARROW_SLOT], 32512);
    // 全部落在系统标准光标号段内且互不重复
    let mut seen = CURSOR_IDS.to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 16, "槽位表存在重复 id");
    assert!(CURSOR_IDS.iter().all(|id| (32512..=32651).contains(id)));
    // 第一槽必须是箭头（兜底源图），且不含只读的 OCR_ICOCUR（32647）
    assert_eq!(ARROW_SLOT, 0);
    assert!(!CURSOR_IDS.contains(&32647));
}

#[test]
fn encode_and_decode_round_trip_all_slots() {
    for slot in 0..CURSOR_IDS.len() {
        let (hx, hy) = encode_slot(slot);
        assert_eq!(decode_slot(hx, hy), Some(slot), "槽位 {slot} 未正确往返");
    }
    // y 非 0 的普通热点不是我们的编码光标（例如 I 形光标热点 (9,10)）
    assert_eq!(decode_slot(9, 10), None);
    assert_eq!(decode_slot(0, 1), None);
    // 越界槽位不算合法编码
    assert_eq!(decode_slot(16, 0), None);
    assert_eq!(decode_slot(u32::MAX, 0), None);
}

#[test]
fn hide_only_when_cursor_is_visible_and_not_suppressed() {
    assert!(should_hide(true, false));
    // 光标本来就不可见（应用自绘光标）或被系统抑制（触摸/无指针输入）：不隐藏
    assert!(!should_hide(false, false));
    assert!(!should_hide(true, true));
    assert!(!should_hide(false, true));
}

#[test]
fn shape_resolution_keeps_current_on_missing_or_invalid_slot() {
    // 取到合法槽位：切换（箭头 → I 形 → 手形）
    assert_eq!(resolve_slot(0, Some(1), 16), 1);
    assert_eq!(resolve_slot(1, Some(13), 16), 13);
    // 取不到（None）或越界：保持当前槽位，不跳回箭头
    assert_eq!(resolve_slot(13, None, 16), 13);
    assert_eq!(resolve_slot(13, Some(16), 16), 13);
    assert_eq!(resolve_slot(4, Some(99), 16), 4);
    // 源图缺失（数量小于表长）时同样不切换
    assert_eq!(resolve_slot(0, Some(2), 2), 0);
}
