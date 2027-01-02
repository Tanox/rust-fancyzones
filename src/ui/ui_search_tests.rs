//! 搜索判定的纯函数测试：归一化、大小写无关命中、分组保留表与行过滤。
//! 都不碰窗口，只验字符串与分组下标。

use super::{filter_rows, hit, keep_groups, normalize, page_has_hit};

#[test]
fn normalize_trims_and_lowercases() {
    assert_eq!(normalize("  高亮 "), Some("高亮".to_string()));
    assert_eq!(normalize("Mouse"), Some("mouse".to_string()));
    // 纯空白等于没输入：此时不搜索
    assert_eq!(normalize("   "), None);
    assert_eq!(normalize(""), None);
}

#[test]
fn hit_is_case_insensitive_substring() {
    assert!(hit("在分区之间移动窗口", Some("移动")));
    assert!(hit("Move window across monitors", Some("across")));
    assert!(hit("Move window across monitors", Some("ACROSS")));
    assert!(!hit("拖动与吸附", Some("appearance")));
    // 未搜索时一律命中
    assert!(hit("任意文字", None));
}

#[test]
fn keep_groups_follows_each_text() {
    let texts = vec![
        "拖动与吸附".to_string(),
        "窗口行为".to_string(),
        "外观".to_string(),
    ];
    assert_eq!(keep_groups(&texts, Some("窗口")), vec![false, true, false]);
    assert_eq!(keep_groups(&texts, None), vec![true, true, true]);
}

#[test]
fn filter_rows_drops_empty_rows_and_groups() {
    const ROW_A: &[usize] = &[0];
    const ROW_B: &[usize] = &[1, 2];
    let rows: &[&[usize]] = &[ROW_A, ROW_B];
    // 只命中 2：第一行整行消失，第二行只剩分组 2
    assert_eq!(filter_rows(rows, &[false, false, true]), vec![vec![2]]);
    // 命中 1：第二行只剩分组 1
    assert_eq!(filter_rows(rows, &[false, true, false]), vec![vec![1]]);
    // 全命中：与原定义一致
    assert_eq!(
        filter_rows(rows, &[true, true, true]),
        vec![vec![0], vec![1, 2]]
    );
    // 全不命中：一页全空
    assert!(filter_rows(rows, &[false, false, false]).is_empty());
}

#[test]
fn page_has_hit_checks_every_group_of_the_page() {
    const ROW_A: &[usize] = &[0];
    const ROW_B: &[usize] = &[1, 2];
    let rows: &[&[usize]] = &[ROW_A, ROW_B];
    assert!(page_has_hit(rows, &[false, false, true]));
    assert!(!page_has_hit(rows, &[false, false, false]));
    // 越界的保留表按「保留」处理，不会误判成空页
    assert!(page_has_hit(rows, &[]));
}
