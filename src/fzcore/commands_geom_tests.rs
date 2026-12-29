use super::*;
use windows::Win32::Foundation::RECT;

fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT {
    RECT {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

#[test]
fn choose_next_zone_picks_directional_neighbor() {
    // 三列布局（调用方传入未占用分区，即已排除窗口当前分区）
    let zones = vec![
        rect(0, 0, 500, 1000),
        rect(500, 0, 1000, 1000),
        rect(1000, 0, 1500, 1000),
    ];
    let left_col = rect(0, 0, 500, 1000);
    let mid_col = rect(500, 0, 1000, 1000);
    let right_col = rect(1000, 0, 1500, 1000);
    let mid = rect(350, 100, 850, 900);
    assert_eq!(choose_next_zone(0x27, &left_col, &zones[1..]), Some(0));
    assert_eq!(choose_next_zone(0x27, &mid_col, &[zones[2]]), Some(0));
    assert_eq!(choose_next_zone(0x25, &mid_col, &[zones[0]]), Some(0));
    // 已在最右侧：右边没有候选
    assert_eq!(choose_next_zone(0x27, &right_col, &[]), None);
    // 未对齐的窗口按中心方向选最近分区（不排除任何分区时左边分区方向相反被跳过）
    assert_eq!(choose_next_zone(0x27, &mid, &zones), Some(1));
    // 上下方向使用 y 轴
    let rows = [rect(0, 0, 1000, 500), rect(0, 500, 1000, 1000)];
    assert_eq!(choose_next_zone(0x28, &rows[0], &rows[1..]), Some(0));
    assert_eq!(choose_next_zone(0x26, &rows[1], &rows[0..1]), Some(0));
}

#[test]
fn choose_next_zone_ignores_backward_and_wide_angles() {
    // 窗口中心 (0,0)，右侧候选中心 (1,50)：方向夹角约 89°（tan>10）被跳过
    let steep = vec![rect(-49, 0, 51, 100)];
    let win = rect(-50, -50, 50, 50);
    assert_eq!(choose_next_zone(0x27, &win, &steep), None);
    // 方向背后（左侧）没有候选
    let behind = vec![rect(0, 0, 100, 100)];
    let win_right = rect(500, 0, 600, 100);
    assert_eq!(choose_next_zone(0x27, &win_right, &behind), None);
    // 非方向键不选
    assert_eq!(choose_next_zone(0x41, &win, &behind), None);
}

#[test]
fn prepare_rect_for_cycling_shifts_by_work_area() {
    let work = rect(0, 0, 1920, 1080);
    let win = rect(100, 200, 500, 600);
    assert_eq!(
        prepare_rect_for_cycling(win, &work, 0x27),
        rect(-1820, 200, -1420, 600)
    );
    assert_eq!(
        prepare_rect_for_cycling(win, &work, 0x25),
        rect(2020, 200, 2420, 600)
    );
    assert_eq!(
        prepare_rect_for_cycling(win, &work, 0x28),
        rect(100, -880, 500, -480)
    );
    assert_eq!(
        prepare_rect_for_cycling(win, &work, 0x26),
        rect(100, 1280, 500, 1680)
    );
}

#[test]
fn index_target_cycles_by_layout_order() {
    let ids = [10, 11, 12];
    // 未吸附：向左落末尾，向右落开头
    assert_eq!(index_target(0x25, &[], &ids, false), Some(2));
    assert_eq!(index_target(0x27, &[], &ids, false), Some(0));
    // 中间按索引移动
    assert_eq!(index_target(0x27, &[11], &ids, false), Some(2));
    assert_eq!(index_target(0x25, &[11], &ids, false), Some(0));
    // 边界：不循环时无目标，循环时绕回另一端
    assert_eq!(index_target(0x25, &[10], &ids, false), None);
    assert_eq!(index_target(0x27, &[12], &ids, false), None);
    assert_eq!(index_target(0x25, &[10], &ids, true), Some(2));
    assert_eq!(index_target(0x27, &[12], &ids, true), Some(0));
    // 空布局或上下方向不处理
    assert_eq!(index_target(0x27, &[], &[], true), None);
    assert_eq!(index_target(0x28, &[], &ids, true), None);
}

#[test]
fn order_monitors_sorts_left_to_right_and_top_to_bottom() {
    let left = rect(0, 0, 1920, 1080);
    let right = rect(1920, 0, 3840, 1080);
    let top = rect(0, -1080, 1920, 0);
    assert_eq!(order_monitors(&[right, left]), vec![1, 0]);
    assert_eq!(order_monitors(&[right, left, top]), vec![2, 1, 0]);
    // 空输入
    assert!(order_monitors(&[]).is_empty());
}
