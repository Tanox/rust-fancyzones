//! `editor_cards_geom.rs` 的纯逻辑单测：列数、内容高、卡片矩形、命中、键盘导航与滚动。

use windows::Win32::Foundation::{POINT, RECT};

use super::*;

fn overlaps(a: RECT, b: RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

fn center(rc: RECT) -> POINT {
    POINT {
        x: (rc.left + rc.right) / 2,
        y: (rc.top + rc.bottom) / 2,
    }
}

#[test]
fn cols_follow_content_width_and_scale() {
    assert_eq!(cols_for(416, 1.0), 2);
    assert_eq!(cols_for(280, 1.0), 1);
    assert_eq!(cols_for(640, 1.0), 3);
    assert_eq!(cols_for(520, 1.25), 2);
    assert_eq!(cols_for(624, 1.5), 2);
    assert_eq!(cols_for(0, 1.0), 1);
}

#[test]
fn name_band_constants_fit_inside_card() {
    // 卡片名称行位于缩略图之上：内边距、名称行与间距不得挤爆卡片
    let name_bottom = NAME_TOP + NAME_H + NAME_GAP;
    assert!(name_bottom < CARD_H);
    assert!(px(CARD_PAD_X, 1.0) * 2 < px(CARD_W, 1.0));
    assert!(px(NAME_H, 1.0) > px(NAME_GAP, 1.0));
    // 段头紧贴在首部留白之下，模板首行卡片正好落在段头下沿
    assert_eq!(templates_head_top(1.0), PAD as i32);
    assert_eq!(templates_top(1.0), 28);
    assert_eq!(
        templates_head_top(1.0) + SEC_HEAD as i32,
        templates_top(1.0)
    );
}

#[test]
fn content_height_matches_formula_and_grows_with_custom_cards() {
    let empty = content_height(6, 0, 2, 1.0);
    let one = content_height(6, 1, 2, 1.0);
    let two = content_height(6, 2, 2, 1.0);
    let three = content_height(6, 3, 2, 1.0);
    let five = content_height(6, 5, 2, 1.0);
    assert_eq!(empty, 518);
    assert_eq!(one, 594);
    // 2 列下 2 张仍占一行（与 1 张同高），第 3 张才另起一行
    assert_eq!(two, 594);
    assert_eq!(three, 730);
    assert_eq!(five, 866);
    assert!(empty < one && one < three && three < five);
}

#[test]
fn card_rects_are_ordered_and_do_not_overlap() {
    let rects = card_rects(6, 3, 2, 1.0);
    assert_eq!(rects.len(), 9);
    for (i, a) in rects.iter().enumerate() {
        assert!(a.right > a.left && a.bottom > a.top);
        assert!(a.top >= 0 && a.bottom <= content_height(6, 3, 2, 1.0));
        for b in rects.iter().skip(i + 1) {
            assert!(!overlaps(*a, *b), "{a:?} 与 {b:?} 重叠");
        }
    }
    // 行优先：0 与 1 同行，2 在 0 的下一行，6 是自定义段第一张
    assert_eq!(rects[0].top, rects[1].top);
    assert_eq!(rects[1].left - rects[0].left, 196);
    assert_eq!(rects[2].top - rects[0].top, 136);
    assert_eq!(rects[6].top, customs_top(6, 2, 1.0));
}

#[test]
fn hit_maps_client_point_with_scroll_offset() {
    let rects = card_rects(6, 1, 2, 1.0);
    for (i, rc) in rects.iter().enumerate() {
        assert_eq!(hit(&rects, center(*rc), 0), Some(i));
    }
    let outside = POINT {
        x: rects[0].left - 1,
        y: rects[0].top,
    };
    assert_eq!(hit(&rects, outside, 0), None);
    // 滚动 100 后，内容坐标第 6 张卡（top-most）的屏幕坐标上移 100
    let mut point = center(rects[6]);
    point.y -= 100;
    assert_eq!(hit(&rects, point, 100), Some(6));
}

#[test]
fn next_index_handles_arrows_home_end_and_edges() {
    let (left, right, up, down) = (Nav::Left, Nav::Right, Nav::Up, Nav::Down);
    assert_eq!(next_index(Some(0), 9, left, 2), None);
    assert_eq!(next_index(Some(0), 9, right, 2), Some(1));
    assert_eq!(next_index(Some(0), 9, up, 2), None);
    assert_eq!(next_index(Some(0), 9, down, 2), Some(2));
    assert_eq!(next_index(Some(0), 9, Nav::Home, 2), Some(0));
    assert_eq!(next_index(Some(0), 9, Nav::End, 2), Some(8));
    assert_eq!(next_index(Some(8), 9, down, 2), None);
    assert_eq!(next_index(Some(8), 9, right, 2), None);
    assert_eq!(next_index(None, 9, right, 2), Some(1));
    assert_eq!(next_index(Some(4), 4, Nav::End, 2), Some(3));
}

#[test]
fn ensure_visible_pulls_cards_back_into_view() {
    let view = 433;
    let below = RECT {
        left: 0,
        top: 500,
        right: 188,
        bottom: 628,
    };
    assert_eq!(ensure_visible(below, 0, view, 8), 636 - view);
    let above = RECT {
        left: 0,
        top: 40,
        right: 188,
        bottom: 168,
    };
    assert_eq!(ensure_visible(above, 200, view, 8), 32);
    let inside = RECT {
        left: 0,
        top: 200,
        right: 188,
        bottom: 328,
    };
    assert_eq!(ensure_visible(inside, 100, view, 8), 100);
}

#[test]
fn clamp_scroll_stays_in_range() {
    assert_eq!(clamp_scroll(-5, 594, 433), 0);
    assert_eq!(clamp_scroll(100, 594, 433), 100);
    assert_eq!(clamp_scroll(999, 594, 433), 161);
    assert_eq!(clamp_scroll(50, 300, 433), 0);
    assert_eq!(clamp_scroll(0, 300, 300), 0);
}

#[test]
fn empty_grid_is_safe() {
    assert_eq!(content_height(0, 0, 2, 1.0), 118);
    assert!(card_rects(0, 0, 2, 1.0).is_empty());
    assert_eq!(hit(&[], POINT { x: 10, y: 10 }, 0), None);
    assert_eq!(next_index(None, 0, Nav::Down, 2), None);
    assert_eq!(next_index(None, 0, Nav::Home, 2), None);
}
