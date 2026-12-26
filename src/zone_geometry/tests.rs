use super::parse::{canvas_zones, grid_zones};
use super::*;
use serde_json::json;

fn approx(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.001,
        "actual {actual} != expected {expected}"
    );
}

#[test]
fn grid_merges_duplicate_cells_and_uses_percentages() {
    let info = json!({
        "rows": 2,
        "columns": 3,
        "rows-percentage": [3000, 7000],
        "columns-percentage": [2500, 5000, 2500],
        "cell-child-map": [[0, 1, 2], [0, 1, 3]]
    });
    let zones = grid_zones(&info);
    assert_eq!(zones.len(), 4);
    // 分区 0：左列整列 25% 宽
    approx(zones[0].left, 0.0);
    approx(zones[0].right, 0.25);
    approx(zones[0].top, 0.0);
    approx(zones[0].bottom, 1.0);
    // 分区 1：中列整列 50% 宽
    approx(zones[1].left, 0.25);
    approx(zones[1].right, 0.75);
    // 分区 2：右上 30% 高
    approx(zones[2].left, 0.75);
    approx(zones[2].right, 1.0);
    approx(zones[2].top, 0.0);
    approx(zones[2].bottom, 0.3);
    // 分区 3：右下
    approx(zones[3].top, 0.3);
    approx(zones[3].bottom, 1.0);
}

#[test]
fn grid_falls_back_to_equal_split_without_map() {
    let info = json!({ "rows": 2, "columns": 2 });
    let zones = grid_zones(&info);
    assert_eq!(zones.len(), 4);
    approx(zones[0].right, 0.5);
    approx(zones[3].left, 0.5);
    approx(zones[3].top, 0.5);
}

#[test]
fn canvas_scales_by_reference_size() {
    let info = json!({
        "ref-width": 2000,
        "ref-height": 1000,
        "zones": [
            { "X": 0, "Y": 0, "width": 1000, "height": 1000 },
            { "X": 1000, "Y": 250, "width": 1000, "height": 500 }
        ]
    });
    let zones = canvas_zones(&info);
    assert_eq!(zones.len(), 2);
    approx(zones[0].right, 0.5);
    approx(zones[0].bottom, 1.0);
    approx(zones[1].left, 0.5);
    approx(zones[1].top, 0.25);
    approx(zones[1].bottom, 0.75);
}

#[test]
fn default_grid_and_rows() {
    let rows = default_zones("rows", 3);
    assert_eq!(rows.len(), 3);
    approx(rows[1].top, 1.0 / 3.0);
    approx(rows[1].bottom, 2.0 / 3.0);
    approx(rows[0].right, 1.0);

    let cols = default_zones("columns", 4);
    assert_eq!(cols.len(), 4);
    approx(cols[3].left, 0.75);

    let grid = default_zones("grid", 4);
    assert_eq!(grid.len(), 4);
    approx(grid[3].left, 0.5);
    approx(grid[3].top, 0.5);

    // Priority Grid 3 为本体预定义形状：25% / 50% / 25%
    let grid3 = default_zones("priority-grid", 3);
    assert_eq!(grid3.len(), 3);
    approx(grid3[0].right, 0.25);
    approx(grid3[1].left, 0.25);
    approx(grid3[1].right, 0.75);
    approx(grid3[2].left, 0.75);

    // Priority Grid 2：左侧 2/3、右侧 1/3
    let grid2 = default_zones("priority-grid", 2);
    assert_eq!(grid2.len(), 2);
    approx(grid2[0].right, 0.6667);
    approx(grid2[1].left, 0.6667);

    // Priority Grid 4：左列整列 + 中列整列 + 右上/右下
    let grid4 = default_zones("priority-grid", 4);
    assert_eq!(grid4.len(), 4);
    approx(grid4[0].right, 0.25);
    approx(grid4[1].right, 0.75);
    approx(grid4[2].top, 0.0);
    approx(grid4[2].bottom, 0.5);
    approx(grid4[3].top, 0.5);
}

#[test]
fn default_focus_has_main_and_side_zones() {
    let zones = default_zones("focus", 3);
    assert_eq!(zones.len(), 3);
    approx(zones[0].right, 0.5);
    approx(zones[0].bottom, 1.0);
    approx(zones[1].left, 0.5);
    approx(zones[1].bottom, 0.5);
    approx(zones[2].top, 0.5);
    approx(zones[2].bottom, 1.0);
}

#[test]
fn zone_at_prefers_containing_smallest_then_nearest() {
    let zones = vec![
        ZoneRect {
            left: 0.0,
            top: 0.0,
            right: 1.0,
            bottom: 1.0,
        },
        ZoneRect {
            left: 0.0,
            top: 0.0,
            right: 0.5,
            bottom: 0.5,
        },
    ];
    assert_eq!(zone_at(&zones, 0.25, 0.25), Some(1));
    assert_eq!(zone_at(&zones, 0.75, 0.75), Some(0));
    // 都没有包含时（缩小大分区模拟间隙）取中心最近
    let gap = vec![
        ZoneRect {
            left: 0.0,
            top: 0.0,
            right: 0.4,
            bottom: 1.0,
        },
        ZoneRect {
            left: 0.6,
            top: 0.0,
            right: 1.0,
            bottom: 1.0,
        },
    ];
    assert_eq!(zone_at(&gap, 0.45, 0.5), Some(0));
    assert_eq!(zone_at(&gap, 0.55, 0.5), Some(1));
    assert_eq!(zone_at(&[], 0.5, 0.5), None);
}

#[test]
fn pixel_rect_maps_to_display_bounds() {
    let zone = ZoneRect {
        left: 0.25,
        top: 0.5,
        right: 0.75,
        bottom: 1.0,
    };
    let (x, y, width, height) = zone_pixel_rect(100, 200, 1000, 800, &zone);
    assert!((x - 350.0).abs() < 0.001);
    assert!((y - 600.0).abs() < 0.001);
    assert!((width - 500.0).abs() < 0.001);
    assert!((height - 400.0).abs() < 0.001);
}
