//! 设置面板布局度量：默认窗口尺寸、行距与分组高度（供构建/排布与单测共用）。
//! 自 v2.0.128 起分组一律单列，开关行放得下「标题 + 两行说明」，说明不再被省略号截断。

/// 默认窗口外框尺寸（逻辑像素）与底部按钮栏高度。
pub(super) const WINDOW_W: i32 = 660;
pub(super) const WINDOW_H: i32 = 760;
pub(super) const BAR_H: i32 = 52;
/// 内容区内边距与分组间距（内容比视口短时按页均分剩余高度，见 `ui_form_layout`）。
pub(super) const PAD_X: i32 = 14;
pub(super) const PAD_Y: i32 = 10;
pub(super) const GAP: i32 = 10;
/// 分组内最大行间距补充量：内容偏少的页把多余高度均摊到分组之间，不留大片死白。
///
/// 上限 44：两三个分组的页（如「关于」= 卡片 264 + 备份 156）视口 637，基础 450，
/// 按 3 份均摊每份 ~62，取 44 时正好把页底剩 ~5px，再大就会把分组撑得彼此疏离。
pub(super) const GAP_FILL_MAX: i32 = 44;
/// 普通行距（热键框、下拉、数值行）与分组框标题区高度。
pub(super) const ROW_STEP: i32 = 26;
pub(super) const GROUP_HEAD: i32 = 40;
/// 自绘开关的行高（标题 + 两行说明）与行距（行高 50 之后留 4 像素）。
pub(super) const TOGGLE_H: i32 = 50;
pub(super) const TOGGLE_STEP: i32 = 54;

pub(super) const fn rows_height(count: i32) -> i32 {
    GROUP_HEAD + count * ROW_STEP
}

/// 全是自绘开关的分组高度。
pub(super) const fn toggle_rows_height(count: i32) -> i32 {
    GROUP_HEAD + count * TOGGLE_STEP
}

/// 关于页自绘卡片的高度、内边距与卡片内三个原生按钮的尺寸（逻辑像素）。
pub(super) const ABOUT_H: i32 = 264;
pub(super) const ABOUT_PAD: i32 = 22;
pub(super) const ABOUT_BTN_W: i32 = 124;
pub(super) const ABOUT_BTN_H: i32 = 28;

/// 分组高度表（下标与 `ui_form_build` 的分组定义一一对应）。
pub(super) const GROUP_HEIGHTS: [i32; 13] = [
    toggle_rows_height(8), // 0 拖动与吸附（8 个自绘开关）
    toggle_rows_height(9), // 1 窗口行为（9 个自绘开关）
    toggle_rows_height(5), // 2 布局切换（5 个自绘开关）
    292,                   // 3 外观（2 个开关 + 高亮色/不透明度 + 3 个颜色行）
    244,                   // 4 布局（列表 + 目标显示器下拉 + 套用按钮）
    155,                   // 5 排除的应用（单列列表 + 右侧添加/删除按钮）
    252,                   // 6 布局名标签（开关 + 位置下拉 + 2 颜色 + 3 数值）
    306,                   // 7 其它（4 个开关 + 重叠算法下拉 + 倍率/时长 2 个数值）
    136,                   // 8 热键（4 个热键框）
    toggle_rows_height(1), // 9 启动（开机自启开关）
    ABOUT_H,               // 10 关于（自绘卡片，含图标/标题/徽标/描述/信息行与按钮行）
    156,                   // 11 备份与恢复
    rows_height(1),        // 12 界面语言（一个下拉框）
];

#[cfg(test)]
mod tests {
    use super::super::tabs::{PageDef, PAGES, TAB_BAR_H};
    use super::*;

    /// 非客户区（标题栏 + 边框）近似高度。
    const FRAME_H: i32 = 39;

    /// 行内并排分组取最高者，按页累加得到内容总高度。
    fn page_content_height(rows: &[&[usize]]) -> i32 {
        if rows.is_empty() {
            return 0;
        }
        let mut y = PAD_Y;
        for row in rows {
            let h = row
                .iter()
                .filter_map(|&group| GROUP_HEIGHTS.get(group))
                .copied()
                .max()
                .unwrap_or(0);
            y += h + GAP;
        }
        y - GAP + PAD_Y
    }

    #[test]
    fn short_pages_fit_without_scroll_and_general_page_scrolls_on_purpose() {
        let view = WINDOW_H - FRAME_H - BAR_H - TAB_BAR_H;
        assert_eq!(view, 637);
        // 「常规」有 17 个开关、说明占两行，单列后必然超一屏，靠滚动解决（不是缺陷）
        let general = page_content_height(PAGES[0].rows);
        assert!(
            general > view && general <= view * 2,
            "常规页内容 {general} 应在 1–2 屏之间"
        );
        for (index, page) in PAGES.iter().enumerate().skip(1) {
            let content = page_content_height(page.rows);
            assert!(
                content <= view,
                "第 {index} 页内容 {content} 超过默认可视高度 {view}"
            );
        }
        assert_eq!(page_content_height(&[]), 0);
    }

    #[test]
    fn pages_cover_all_groups_exactly_once() {
        let mut seen: Vec<usize> = PAGES
            .iter()
            .flat_map(|page: &PageDef| page.rows.iter().flat_map(|row| row.iter().copied()))
            .collect();
        seen.sort_unstable();
        assert_eq!(GROUP_HEIGHTS.len(), 13);
        assert_eq!(seen, (0..13).collect::<Vec<_>>());
    }
}
