//! 网格边线交互单测：边线命中（水平/垂直与更近优先）、拖动重分配与磁吸、下限与无变化判定。

use super::*;
use crate::editor_templates::equal_percent;

fn grid(rows: usize, cols: usize) -> GridInfo {
    let map = (0..rows)
        .map(|r| (0..cols).map(|c| (r * cols + c) as i32).collect())
        .collect();
    GridInfo {
        rows,
        cols,
        row_percent: equal_percent(rows),
        col_percent: equal_percent(cols),
        cell_map: map,
    }
}

fn vertical(index: usize) -> Divider {
    Divider {
        horizontal: false,
        index,
    }
}

#[test]
fn divider_at_prefers_the_closer_edge() {
    let gi = grid(2, 2);
    assert_eq!(divider_at(&gi, 0.49, 0.2, 0.03, 0.03), Some(vertical(1)));
    assert_eq!(
        divider_at(&gi, 0.2, 0.51, 0.03, 0.03),
        Some(Divider {
            horizontal: true,
            index: 1
        })
    );
    // 两轴都在阈值内时取比例更近的一条
    assert_eq!(divider_at(&gi, 0.495, 0.48, 0.03, 0.03), Some(vertical(1)));
    // 工作面内部非边线处与越界坐标都不命中
    assert_eq!(divider_at(&gi, 0.2, 0.2, 0.03, 0.03), None);
    assert_eq!(divider_at(&gi, -0.1, 0.5, 0.03, 0.03), None);
    // 单行单列没有内部边线
    assert_eq!(divider_at(&grid(1, 1), 0.5, 0.5, 0.03, 0.03), None);
}

#[test]
fn resize_percents_moves_adjacent_pair_and_snaps_to_even_split() {
    let gi = grid(2, 2);
    // 垂直边线拖到 0.3：列比例 [3000, 7000]，行不变
    assert_eq!(
        resize_percents(&gi, vertical(1), 0.3),
        Some((vec![5000, 5000], vec![3000, 7000]))
    );
    // 靠近均分点（0.5 ± 4%）时磁吸对齐：0.47 回到 5000，与当前一致视为无变化
    assert_eq!(resize_percents(&gi, vertical(1), 0.47), None);
    // 超出 5% 下限时钳制到 [500, 9500]
    assert_eq!(
        resize_percents(&gi, vertical(1), 0.01),
        Some((vec![5000, 5000], vec![500, 9500]))
    );
    // 水平边线只改行比例
    assert_eq!(
        resize_percents(
            &gi,
            Divider {
                horizontal: true,
                index: 1
            },
            0.8
        ),
        Some((vec![8000, 2000], vec![5000, 5000]))
    );
}

#[test]
fn resize_percents_handles_three_columns_and_rejects_bad_divider() {
    let gi = grid(1, 3);
    // 第二与第三列之间的边线（index 2）拖到 0.5：前一段保持 3333，两段重新分配为 1667 / 5000
    assert_eq!(
        resize_percents(&gi, vertical(2), 0.5),
        Some((vec![10000], vec![3333, 1667, 5000]))
    );
    // 均分位置 index 2 / 3 ≈ 0.6667，拖到 0.65 落入磁吸范围 → 对齐到 6667（3334 / 3333）
    assert_eq!(
        resize_percents(&gi, vertical(2), 0.65),
        Some((vec![10000], vec![3333, 3334, 3333]))
    );
    // 非法边线下标
    assert_eq!(resize_percents(&gi, vertical(0), 0.5), None);
    assert_eq!(resize_percents(&gi, vertical(3), 0.5), None);
}
