//! 卡片网格的纯几何：列数、内容高度、卡片矩形、命中、键盘导航与滚动钳制。
//! 不含任何 HWND/GDI；卡片控件（`editor_cards*.rs`）与绘制共用这一套度量常量。

use windows::Win32::Foundation::{POINT, RECT};

/// 卡片与段落的逻辑度量（调用方按 `scale` 经 `px` 取整）。
pub(crate) const CARD_W: f32 = 188.0;
pub(crate) const CARD_H: f32 = 128.0;
pub(crate) const CARD_GAP: f32 = 8.0;
pub(crate) const SEC_HEAD: f32 = 24.0;
pub(crate) const SEC_GAP: f32 = 10.0;
pub(crate) const PAD: f32 = 4.0;
pub(crate) const SB_W: f32 = 16.0;
pub(crate) const EMPTY_H: f32 = 52.0;
/// 卡片名称行与缩略图的内边距（逻辑 px）。
pub(crate) const CARD_PAD_X: f32 = 8.0;
pub(crate) const NAME_TOP: f32 = 6.0;
pub(crate) const NAME_H: f32 = 18.0;
pub(crate) const NAME_GAP: f32 = 4.0;

/// 键盘导航方向（T-88c T02 的卡片控件 `editor_cards*.rs` 把 VK 映射到这里）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Nav {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

/// 逻辑像素 → 设备像素（四舍五入）。
pub(crate) fn px(v: f32, scale: f32) -> i32 {
    (v * scale).round() as i32
}

fn rows_for(count: usize, cols: usize) -> i32 {
    let c = cols.max(1);
    ((count + c - 1) / c) as i32
}

fn block_h(rows: i32, scale: f32) -> i32 {
    if rows <= 0 {
        0
    } else {
        rows * px(CARD_H, scale) + (rows - 1) * px(CARD_GAP, scale)
    }
}

/// 列数：内容宽（去掉预留滚动条）能放几张卡片，至少 1 列。
pub(crate) fn cols_for(view_w: i32, scale: f32) -> usize {
    let content = view_w - px(SB_W, scale);
    let step = px(CARD_W, scale) + px(CARD_GAP, scale);
    if step <= 0 {
        return 1;
    }
    ((content + px(CARD_GAP, scale)) / step).max(1) as usize
}

/// 模板段段头的 top（含首部留白）。
pub(crate) fn templates_head_top(scale: f32) -> i32 {
    px(PAD, scale)
}

/// 模板段第一行卡片的 top（段头之下）。
pub(crate) fn templates_top(scale: f32) -> i32 {
    px(PAD, scale) + px(SEC_HEAD, scale)
}

/// 自定义段段头的 top（模板段之后 + 段间距）。
pub(crate) fn customs_head_top(template_count: usize, cols: usize, scale: f32) -> i32 {
    templates_top(scale) + block_h(rows_for(template_count, cols), scale) + px(SEC_GAP, scale)
}

/// 自定义段第一行卡片的 top。
pub(crate) fn customs_top(template_count: usize, cols: usize, scale: f32) -> i32 {
    customs_head_top(template_count, cols, scale) + px(SEC_HEAD, scale)
}

/// 内容总高（两段段头 + 卡块 + 段间距 + 空状态 / 首尾留白）。
pub(crate) fn content_height(
    template_count: usize,
    custom_count: usize,
    cols: usize,
    scale: f32,
) -> i32 {
    let custom_h = if custom_count > 0 {
        block_h(rows_for(custom_count, cols), scale)
    } else {
        px(EMPTY_H, scale)
    };
    customs_top(template_count, cols, scale) + custom_h + px(PAD, scale)
}

/// 全部卡片矩形（内容坐标，未减滚动偏移）：先模板段后自定义段，各自按行优先排列。
pub(crate) fn card_rects(
    template_count: usize,
    custom_count: usize,
    cols: usize,
    scale: f32,
) -> Vec<RECT> {
    let cols = cols.max(1);
    let w = px(CARD_W, scale);
    let h = px(CARD_H, scale);
    let gap = px(CARD_GAP, scale);
    let left = px(PAD, scale);
    let sections = [
        (templates_top(scale), template_count),
        (customs_top(template_count, cols, scale), custom_count),
    ];
    let mut out = Vec::with_capacity(template_count + custom_count);
    for (top, count) in sections {
        for i in 0..count {
            let x = left + (i % cols) as i32 * (w + gap);
            let y = top + (i / cols) as i32 * (h + gap);
            out.push(RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            });
        }
    }
    out
}

/// 客户区坐标（`pt`）在滚动偏移 `scroll` 下命中的卡片下标。
pub(crate) fn hit(rects: &[RECT], pt: POINT, scroll: i32) -> Option<usize> {
    rects.iter().position(|rc| {
        pt.x >= rc.left && pt.x < rc.right && pt.y + scroll >= rc.top && pt.y + scroll < rc.bottom
    })
}

/// 键盘导航：返回目标下标；越界或不可移动返回 `None`（调用方保持不动）。
pub(crate) fn next_index(cur: Option<usize>, len: usize, nav: Nav, cols: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let cols = cols.max(1) as i32;
    let last = (len - 1) as i32;
    let base = cur.unwrap_or(0).min(len - 1) as i32;
    let target = match nav {
        Nav::Home => 0,
        Nav::End => last,
        Nav::Left if base % cols == 0 => return None,
        Nav::Left => base - 1,
        Nav::Right if base % cols == cols - 1 || base + 1 > last => return None,
        Nav::Right => base + 1,
        Nav::Up if base < cols => return None,
        Nav::Up => base - cols,
        Nav::Down if base + cols > last => return None,
        Nav::Down => base + cols,
    };
    (0..=last).contains(&target).then_some(target as usize)
}

/// 滚动偏移钳制到 `[0, content_h - view_h]`。
pub(crate) fn clamp_scroll(scroll: i32, content_h: i32, view_h: i32) -> i32 {
    scroll.clamp(0, (content_h - view_h).max(0))
}

/// 让内容坐标里的卡片矩形可见：滚出上下边界时把它顶回视野（`margin` 为上下余量），
/// 结果再经 `clamp_scroll` 兜底。
pub(crate) fn ensure_visible(rc: RECT, scroll: i32, view_h: i32, margin: i32) -> i32 {
    let top = rc.top - margin;
    let bottom = rc.bottom + margin;
    if top < scroll {
        top
    } else if bottom > scroll + view_h {
        bottom - view_h
    } else {
        scroll
    }
}

#[cfg(test)]
#[path = "editor_cards_geom_tests.rs"]
mod tests;
