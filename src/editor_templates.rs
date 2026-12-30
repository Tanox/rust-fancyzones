//! 布局编辑器「新建」的内置网格模板（形状与词条键）；模板 0 为默认 2×2 网格。

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GridTemplate {
    pub(crate) label_key: &'static str,
    pub(crate) rows: usize,
    pub(crate) cols: usize,
}

pub(crate) const TEMPLATES: &[GridTemplate] = &[
    GridTemplate {
        label_key: "editor_tpl_grid_2x2",
        rows: 2,
        cols: 2,
    },
    GridTemplate {
        label_key: "editor_tpl_cols_2",
        rows: 1,
        cols: 2,
    },
    GridTemplate {
        label_key: "editor_tpl_cols_3",
        rows: 1,
        cols: 3,
    },
    GridTemplate {
        label_key: "editor_tpl_rows_2",
        rows: 2,
        cols: 1,
    },
    GridTemplate {
        label_key: "editor_tpl_rows_3",
        rows: 3,
        cols: 1,
    },
    GridTemplate {
        label_key: "editor_tpl_grid_3x3",
        rows: 3,
        cols: 3,
    },
];

/// 按下标取模板（越界回退到默认 2×2 网格）。
pub(crate) fn get(index: usize) -> GridTemplate {
    TEMPLATES.get(index).copied().unwrap_or(TEMPLATES[0])
}

/// 均分百分比：`count` 份按千分比分配，余数补到最后一格（如 3 份为 `[3333, 3333, 3334]`）。
pub(crate) fn equal_percent(count: usize) -> Vec<i32> {
    if count == 0 {
        return Vec::new();
    }
    let count = count as i32;
    let base = 10000 / count;
    let mut out = vec![base; count as usize];
    out[count as usize - 1] = 10000 - base * (count - 1);
    out
}

/// 网格的 `cell-child-map`：每格一个独立分区编号（按行优先 0..rows*cols）。
pub(crate) fn cell_map(rows: usize, cols: usize) -> Vec<Vec<i32>> {
    (0..rows)
        .map(|r| (0..cols).map(|c| (r * cols + c) as i32).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_template_is_default_2x2_grid() {
        let first = get(0);
        assert_eq!((first.rows, first.cols), (2, 2));
        assert_eq!(get(999), first);
        assert!(TEMPLATES.len() >= 6);
    }

    #[test]
    fn equal_percent_sums_to_ten_thousand() {
        for count in 1..=8 {
            let parts = equal_percent(count);
            assert_eq!(parts.len(), count);
            assert_eq!(parts.iter().sum::<i32>(), 10000);
        }
        assert_eq!(equal_percent(3), vec![3333, 3333, 3334]);
        assert!(equal_percent(0).is_empty());
    }

    #[test]
    fn cell_map_is_row_major() {
        assert_eq!(cell_map(2, 2), vec![vec![0, 1], vec![2, 3]]);
        assert_eq!(cell_map(1, 3), vec![vec![0, 1, 2]]);
        assert_eq!(cell_map(3, 1), vec![vec![0], vec![1], vec![2]]);
    }
}
