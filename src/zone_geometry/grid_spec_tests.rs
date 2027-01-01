//! `grid_spec.rs` 的单测：行列上限、`cell-child-map` 形状容错与百分比边界换算。

use super::*;
use serde_json::json;

#[test]
fn dims_clamps_and_rejects_non_positive() {
    assert_eq!(dims(&json!({ "rows": 3, "columns": 2 })), Some((3, 2)));
    assert_eq!(
        dims(&json!({ "rows": 100_000, "columns": 1 })),
        Some((256, 1))
    );
    assert_eq!(dims(&json!({ "rows": -3, "columns": 2 })), None);
    assert_eq!(dims(&json!({ "columns": 2 })), None);
}

#[test]
fn cell_map_falls_back_to_row_major_on_bad_shape() {
    let info = json!({ "rows": 2, "columns": 2, "cell-child-map": [[0, 0], [1]] });
    assert_eq!(
        cell_map(info.get("cell-child-map"), 2, 2),
        vec![vec![0, 1], vec![2, 3]]
    );
    let good = json!({ "cell-child-map": [[2, 2], [2, 7]] });
    assert_eq!(
        cell_map(good.get("cell-child-map"), 2, 2),
        vec![vec![2, 2], vec![2, 7]]
    );
}

#[test]
fn edges_normalize_sum_and_degrade_to_equal() {
    // 总和 40 → 按比例归一化，末位固定为 1.0
    assert_eq!(edges(&[10, 30], 2), vec![0.0, 0.25, 1.0]);
    // 长度不符 / 全 0 都退化为均分
    assert_eq!(edges(&[10], 2), vec![0.0, 0.5, 1.0]);
    assert_eq!(edges(&[0, 0], 2), vec![0.0, 0.5, 1.0]);
    assert_eq!(edges(&[], 0), vec![0.0]);
}
