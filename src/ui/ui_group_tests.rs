//! 自绘分组框的纯函数单测：折叠高度、控件 id 反查与标题条命中。

use super::*;

/// 折叠后只剩标题条，展开时沿用分组定义的原始高度。
#[test]
fn height_for_switches_between_title_and_full() {
    assert_eq!(height_for(true, 292), TITLE_H);
    assert_eq!(height_for(false, 292), 292);
    assert_eq!(TITLE_H, 30);
}

/// 分组 id 从 `ID_BASE` 起连续编号，非分组框（更小的 id）一律不认。
#[test]
fn group_index_reads_id_offset() {
    assert_eq!(group_index(ID_BASE), Some(0));
    assert_eq!(group_index(ID_BASE + 12), Some(12));
    assert_eq!(group_index(ID_BASE - 1), None);
    assert_eq!(group_index(0), None);
}

/// 标题条命中判定：0..band-1 命中，band 及以下不命中，负坐标不命中。
#[test]
fn in_title_covers_title_band() {
    assert!(in_title(0, 30));
    assert!(in_title(29, 30));
    assert!(!in_title(30, 30));
    assert!(!in_title(-1, 30));
}
