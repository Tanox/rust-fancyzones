//! 卡片缩略图的几何：把布局换算成归一化分区（0..1），再等比映射进卡片的缩略图框。
//! 当前由 `src/editor.rs` 以 `#[cfg(test)]` 挂载（消费者是 T-88c T02 的卡片控件）；
//! T-88c T02 启用时只删 `editor.rs` 里 `mod thumbs;` 上的 `#[cfg(test)]`，不改本文件。

use windows::Win32::Foundation::RECT;

use crate::backend::ZoneRect;
use crate::zone_geometry::zones_from_grid;

use super::data::EditorLayout;
use super::params::TargetMonitor;
use super::preview;
use crate::editor_templates as templates;

/// 布局 → 归一化分区（0..1，相对目标工作区）；复用预览同一套几何（含间距内缩与画布分区）。
pub(crate) fn zones_of(layout: &EditorLayout, work: &TargetMonitor) -> Vec<ZoneRect> {
    let w = work.work_w.max(1) as f32;
    let h = work.work_h.max(1) as f32;
    preview::preview_zones(layout, work)
        .into_iter()
        .map(|zone| ZoneRect {
            left: zone.rect.left as f32 / w,
            top: zone.rect.top as f32 / h,
            right: zone.rect.right as f32 / w,
            bottom: zone.rect.bottom as f32 / h,
        })
        .collect()
}

/// 模板段第 `index` 张卡的分区：与新建布局写入的网格同源（行列均分 + 每格独立分区）。
pub(crate) fn template_zones(index: usize) -> Vec<ZoneRect> {
    let tpl = templates::get(index);
    zones_from_grid(
        &templates::equal_percent(tpl.rows),
        &templates::equal_percent(tpl.cols),
        &templates::cell_map(tpl.rows, tpl.cols),
    )
}

/// 归一化分区 → 缩略图框内矩形（各边线性映射；框退化或无分区返回空；单边至少 1px 且不越框）。
pub(crate) fn fit(zones: &[ZoneRect], bounds: RECT) -> Vec<RECT> {
    let w = bounds.right - bounds.left;
    let h = bounds.bottom - bounds.top;
    if w <= 0 || h <= 0 {
        return Vec::new();
    }
    zones.iter().map(|z| fit_one(z, bounds, w, h)).collect()
}

fn fit_one(zone: &ZoneRect, bounds: RECT, w: i32, h: i32) -> RECT {
    let map_x = |v: f32| bounds.left + (v.clamp(0.0, 1.0) * w as f32).round() as i32;
    let map_y = |v: f32| bounds.top + (v.clamp(0.0, 1.0) * h as f32).round() as i32;
    // 起点收进框内（保证还有 1px 可画），终点至少比起点的下一像素、且不越过框右/下沿
    let left = map_x(zone.left).min(bounds.right - 1).max(bounds.left);
    let top = map_y(zone.top).min(bounds.bottom - 1).max(bounds.top);
    RECT {
        left,
        top,
        right: map_x(zone.right).max(left + 1).min(bounds.right),
        bottom: map_y(zone.bottom).max(top + 1).min(bounds.bottom),
    }
}

#[cfg(test)]
#[path = "editor_thumbs_tests.rs"]
mod tests;
