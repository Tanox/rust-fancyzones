//! `editor_thumbs.rs` 的纯逻辑单测：模板分区同源、布局归一化、缩略图线性映射与边界钳制。

use windows::Win32::Foundation::RECT;

use crate::backend::ZoneRect;
use crate::zone_geometry::zones_from_grid;

use super::super::{data::EditorLayout, grid::GridInfo, params::TargetMonitor};
use super::{fit, template_zones, zones_of};
use crate::editor_templates as templates;

fn bounds(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn zone(left: f32, top: f32, right: f32, bottom: f32) -> ZoneRect {
    ZoneRect {
        left,
        top,
        right,
        bottom,
    }
}

fn assert_close(actual: &ZoneRect, expected: &ZoneRect) {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
    assert!(
        near(actual.left, expected.left)
            && near(actual.top, expected.top)
            && near(actual.right, expected.right)
            && near(actual.bottom, expected.bottom),
        "分区不一致：{actual:?} != {expected:?}"
    );
}

fn grid_layout() -> EditorLayout {
    EditorLayout {
        uuid: "{11111111-2222-3333-4444-555555555555}".to_string(),
        name: "测试网格".to_string(),
        kind: "grid".to_string(),
        spacing: 0,
        show_spacing: false,
        sensitivity_radius: 20,
        grid: Some(GridInfo {
            rows: 2,
            cols: 2,
            row_percent: vec![5000, 5000],
            col_percent: vec![5000, 5000],
            cell_map: vec![vec![0, 1], vec![2, 3]],
        }),
        canvas: None,
    }
}

fn monitor() -> TargetMonitor {
    TargetMonitor {
        label: "测试显示器".to_string(),
        name: r"\\.\DISPLAY1".to_string(),
        number: 1,
        work_w: 1920,
        work_h: 1080,
    }
}

#[test]
fn template_zones_match_editor_templates_grid() {
    let all = templates::TEMPLATES;
    for (index, tpl) in all.iter().enumerate() {
        let zones = template_zones(index);
        assert_eq!(zones.len(), tpl.rows * tpl.cols, "模板 {index} 分区数");
        let expected = zones_from_grid(
            &templates::equal_percent(tpl.rows),
            &templates::equal_percent(tpl.cols),
            &templates::cell_map(tpl.rows, tpl.cols),
        );
        assert_eq!(zones.len(), expected.len());
        for (actual, want) in zones.iter().zip(expected.iter()) {
            assert_close(actual, want);
        }
    }
    // 越界索引回退到默认 2×2 网格（4 个分区）
    assert_eq!(template_zones(all.len() + 5).len(), 4);
}

#[test]
fn zones_of_normalizes_grid_layout_into_unit_square() {
    let zones = zones_of(&grid_layout(), &monitor());
    assert_eq!(zones.len(), 4);
    for z in &zones {
        assert!(z.left >= 0.0 && z.top >= 0.0);
        assert!(z.right <= 1.0 && z.bottom <= 1.0);
        assert!(z.right > z.left && z.bottom > z.top);
    }
    // 2×2 均分：左上角分区占满前一半
    assert_close(&zones[0], &zone(0.0, 0.0, 0.5, 0.5));
}

#[test]
fn fit_maps_linearly_into_bounds() {
    let square = vec![zone(0.25, 0.25, 0.75, 0.75)];
    let rects = fit(&square, bounds(0, 0, 100, 100));
    assert_eq!(rects, vec![bounds(25, 25, 75, 75)]);

    let offset = fit(&square, bounds(10, 20, 110, 120));
    assert_eq!(offset, vec![bounds(35, 45, 85, 95)]);

    // 超出 0..1 的归一化值被钳到框内
    let overflow = vec![zone(-0.2, -0.2, 1.2, 1.2)];
    assert_eq!(
        fit(&overflow, bounds(0, 0, 100, 100)),
        vec![bounds(0, 0, 100, 100)]
    );
}

#[test]
fn fit_floors_one_pixel_and_handles_degenerate_bounds() {
    let zones = vec![zone(0.0, 0.0, 0.5, 1.0), zone(0.5, 0.0, 1.0, 1.0)];
    // 框退化（宽或高 <= 0）一律返回空
    assert!(fit(&zones, bounds(10, 0, 10, 100)).is_empty());
    assert!(fit(&zones, bounds(0, 50, 100, 50)).is_empty());
    assert!(fit(&zones, bounds(20, 20, 10, 10)).is_empty());
    // 空分区列表返回空
    assert!(fit(&[], bounds(0, 0, 100, 100)).is_empty());
    // 1×1 框：每个分区至少 1px 且不越框
    let tight = fit(&zones, bounds(0, 0, 1, 1));
    for rect in &tight {
        assert!(rect.right > rect.left && rect.bottom > rect.top);
        assert!(rect.right <= 1 && rect.bottom <= 1);
        assert!(rect.left >= 0 && rect.top >= 0);
    }
}
