use super::*;
use windows::Win32::Foundation::{POINT, RECT};

fn zone(id: usize, l: i32, t: i32, r: i32, b: i32) -> PixelZone {
    PixelZone {
        id,
        rect: RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        },
    }
}

#[test]
fn hit_picks_smallest_and_respects_sensitivity() {
    let zones = vec![zone(0, 0, 0, 1000, 1000), zone(1, 0, 0, 500, 500)];
    let pt = POINT { x: 100, y: 100 };
    assert_eq!(zone_at(&zones, pt, 0, 0), Some(1));
    let pt2 = POINT { x: 800, y: 800 };
    assert_eq!(zone_at(&zones, pt2, 0, 0), Some(0));
    // 最大面积算法
    assert_eq!(zone_at(&zones, pt, 0, 1), Some(0));

    // 间隙内只命中一个分区且非严格包含：按上游规则视为未命中
    let split = vec![zone(10, 0, 0, 400, 1000), zone(11, 600, 0, 1000, 1000)];
    assert_eq!(zone_at(&split, POINT { x: 405, y: 500 }, 20, 0), None);
    assert_eq!(zone_at(&split, POINT { x: 595, y: 500 }, 20, 0), None);
    // 超出灵敏度不命中
    assert_eq!(zone_at(&split, POINT { x: 500, y: 500 }, 20, 0), None);
    // 严格包含（右边界为开区间）
    assert_eq!(zone_at(&split, POINT { x: 399, y: 500 }, 20, 0), Some(10));
    assert_eq!(zone_at(&split, POINT { x: 400, y: 500 }, 20, 0), None);
    // 窄间隙同时被两个分区灵敏度覆盖且不重叠：返回全部分区
    let narrow = vec![zone(10, 0, 0, 400, 1000), zone(11, 430, 0, 1000, 1000)];
    assert_eq!(
        zones_at(&narrow, POINT { x: 415, y: 500 }, 20, 0),
        vec![10, 11]
    );
    // 最近中心
    assert_eq!(zone_at(&zones, POINT { x: 450, y: 450 }, 0, 3), Some(0));
}

#[test]
fn positional_algorithm_selects_by_subregion() {
    // 两个重叠分区（500×500 落在 1000×1000 内），Positional 按命中交叠区沿 x 等分
    let zones = vec![zone(0, 0, 0, 1000, 1000), zone(1, 0, 0, 500, 500)];
    assert_eq!(zone_at(&zones, POINT { x: 100, y: 100 }, 0, 2), Some(0));
    assert_eq!(zone_at(&zones, POINT { x: 450, y: 450 }, 0, 2), Some(1));
    // 最小面积算法两点都选小分区，说明 2 与 0 不再等价
    assert_eq!(zone_at(&zones, POINT { x: 100, y: 100 }, 0, 0), Some(1));
    assert_eq!(zone_at(&zones, POINT { x: 450, y: 450 }, 0, 0), Some(1));

    // 中心几乎重合（距离平方 ≤ 75）时最近中心退化为比较面积（不按到光标距离）
    let near = vec![zone(0, 0, 0, 100, 100), zone(1, 0, 0, 110, 110)];
    assert_eq!(zone_at(&near, POINT { x: 95, y: 95 }, 0, 3), Some(0));
}

#[test]
fn direction_picks_neighbor_zone() {
    // 三列布局
    let zones = vec![
        zone(0, 0, 0, 500, 1000),
        zone(1, 500, 0, 1000, 1000),
        zone(2, 1000, 0, 1500, 1000),
    ];
    let win = RECT {
        left: 0,
        top: 0,
        right: 500,
        bottom: 1000,
    };
    assert_eq!(zone_in_direction(&zones, &win, Some(0), 0x27), Some(1));
    assert_eq!(zone_in_direction(&zones, &win, Some(1), 0x27), Some(2));
    assert_eq!(zone_in_direction(&zones, &win, Some(1), 0x25), Some(0));
    assert_eq!(zone_in_direction(&zones, &win, Some(2), 0x27), None);
    // 未吸附（窗口中心不在该分区中心）：向右选右边中心最近的分区
    let mid = RECT {
        left: 350,
        top: 100,
        right: 850,
        bottom: 900,
    };
    assert_eq!(zone_in_direction(&zones, &mid, None, 0x27), Some(1));
}

#[test]
fn vertical_direction_uses_y_axis() {
    let zones = vec![zone(0, 0, 0, 1000, 500), zone(1, 0, 500, 1000, 1000)];
    let win = RECT {
        left: 0,
        top: 0,
        right: 1000,
        bottom: 500,
    };
    assert_eq!(zone_in_direction(&zones, &win, Some(0), 0x28), Some(1));
    assert_eq!(zone_in_direction(&zones, &win, Some(1), 0x26), Some(0));
}

#[test]
fn combined_range_covers_zones_inside_union_bounds() {
    // 2×2 网格：左上 0、右上 1、左下 2、右下 3
    let zones = vec![
        zone(0, 0, 0, 500, 500),
        zone(1, 500, 0, 1000, 500),
        zone(2, 0, 500, 500, 1000),
        zone(3, 500, 500, 1000, 1000),
    ];
    // 从左上拖到右下：包围整个工作区，四个分区全部纳入
    assert_eq!(combined_zone_range(&zones, &[0], &[3]), vec![0, 1, 2, 3]);
    // 同一列上下两格：包围左半区，恰好 0 与 2
    assert_eq!(combined_zone_range(&zones, &[0], &[2]), vec![0, 2]);
    // 当前为空时仍只覆盖初始分区
    assert_eq!(combined_zone_range(&zones, &[1], &[]), vec![1]);
    // 无效编号全部忽略：无包围矩形
    assert_eq!(combined_zone_range(&zones, &[9], &[]), Vec::<usize>::new());
}
