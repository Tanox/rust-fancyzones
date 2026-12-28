use super::{canvas_zones, grid_zones};
use serde_json::json;

fn approx(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.001,
        "actual {actual} != expected {expected}"
    );
}

#[test]
fn grid_rejects_non_rectangular_merge() {
    // 编号 0 出现在对角格：不是矩形，退化为两格独立分区
    let info = json!({
        "rows": 2,
        "columns": 2,
        "cell-child-map": [[0, 1], [2, 0]]
    });
    let zones = grid_zones(&info);
    assert_eq!(zones.len(), 4);
    approx(zones[0].right, 0.5);
    approx(zones[0].bottom, 0.5);
    approx(zones[1].left, 0.5);
    approx(zones[1].top, 0.5);
    // 其余两格仍为各自分区
    approx(zones[2].left, 0.5);
    approx(zones[3].top, 0.5);
}

#[test]
fn grid_normalizes_percentages_by_actual_sum() {
    let info = json!({
        "rows": 1,
        "columns": 2,
        "rows-percentage": [20000],
        "columns-percentage": [10000, 10000]
    });
    let zones = grid_zones(&info);
    assert_eq!(zones.len(), 2);
    approx(zones[0].right, 0.5);
    approx(zones[1].left, 0.5);
    approx(zones[1].right, 1.0);
}

#[test]
fn canvas_skips_degenerate_zones() {
    let info = json!({
        "ref-width": 1000,
        "ref-height": 1000,
        "zones": [
            { "X": 0, "Y": 0, "width": 500, "height": 1000 },
            { "X": 5000, "Y": 0, "width": 500, "height": 1000 }
        ]
    });
    let zones = canvas_zones(&info);
    assert_eq!(zones.len(), 1);
    approx(zones[0].right, 0.5);
}
