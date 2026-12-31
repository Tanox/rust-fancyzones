//! 探针：卡片网格重建所需的纯函数（缩略图分区、卡片几何、命中与滚动），
//! 不创建窗口、不写盘；由 `editor_probe.rs` 的 `run()` 调用。

use std::path::Path;

use windows::Win32::Foundation::{POINT, RECT};

use super::super::cards_geom as geom;
use super::super::{data, params, thumbs};
use super::{result, ProbeResult};

fn inside(rc: RECT, bounds: RECT) -> bool {
    rc.left >= bounds.left
        && rc.top >= bounds.top
        && rc.right <= bounds.right
        && rc.bottom <= bounds.bottom
}

pub(super) fn check(dir: &Path) -> ProbeResult {
    let name = "编辑器卡片布局与缩略图";
    let target = params::load_target_in(dir);
    let layouts = data::load_layouts_in(dir).unwrap_or_default();
    let templates = crate::editor_templates::TEMPLATES.len();
    let custom = layouts.len();
    let scale = 1.0_f32;
    let cols = geom::cols_for(416, scale);
    let rects = geom::card_rects(templates, custom, cols, scale);
    let content_h = geom::content_height(templates, custom, cols, scale);

    let count_ok = cols >= 1 && rects.len() == templates + custom;
    let content_ok = rects
        .last()
        .is_some_and(|rc| content_h >= rc.bottom + geom::px(geom::PAD, scale));
    let hit_ok = rects.last().is_some_and(|rc| {
        let pt = POINT {
            x: (rc.left + rc.right) / 2,
            y: (rc.top + rc.bottom) / 2,
        };
        geom::hit(&rects, pt, 0) == Some(rects.len() - 1)
    });
    let scroll_ok = geom::clamp_scroll(
        content_h,
        content_h,
        rects.first().map_or(0, |rc| rc.bottom),
    ) <= content_h;

    let thumb = RECT {
        left: 0,
        top: 0,
        right: geom::px(geom::CARD_W - geom::CARD_PAD_X * 2.0, scale),
        bottom: geom::px(
            geom::CARD_H - geom::NAME_TOP - geom::NAME_H - geom::NAME_GAP - geom::CARD_PAD_X,
            scale,
        ),
    };
    let mut zones_ok = true;
    let mut fitted_total = 0;
    for index in 0..templates {
        let zones = thumbs::template_zones(index);
        let fitted = thumbs::fit(&zones, thumb);
        zones_ok &= !zones.is_empty() && fitted.len() == zones.len();
        zones_ok &= fitted.iter().all(|rc| inside(*rc, thumb));
        fitted_total += fitted.len();
    }
    for layout in &layouts {
        let zones = thumbs::zones_of(layout, &target);
        let fitted = thumbs::fit(&zones, thumb);
        zones_ok &= !zones.is_empty() && fitted.len() == zones.len();
        zones_ok &= fitted.iter().all(|rc| inside(*rc, thumb));
        fitted_total += fitted.len();
    }

    let ok = count_ok && content_ok && hit_ok && scroll_ok && zones_ok;
    result(
        name,
        ok,
        format!(
            "模板={templates} 自定义={custom} 列={cols} 卡片矩形={} 内容高={content_h} \
             命中={hit_ok} 缩略图={fitted_total} 区 缩略图合法={zones_ok}",
            rects.len()
        ),
    )
}
