//! 编辑器分区预览：按目标显示器工作区等比缩放，分区换算复用本体 `zones::zones_for`（同一套几何解析与间距规则），绘制复用覆盖层 `overlay_render::paint_zones`。

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

use crate::fzcore::applied::AppliedLayout;
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::overlay_render::{paint_zones, zone_style, ZoneStyle};
use crate::fzcore::settings::Settings;
use crate::fzcore::zones::{self, PixelZone};
use crate::monitors::Monitor;
use crate::zone_geometry::zones_from_grid;

use super::canvas;
use super::data::EditorLayout;
use super::params::TargetMonitor;

/// 预览区留白底色、工作区底板色与工作区边框色。
pub(crate) const BG_COLOR: COLORREF = COLORREF(0x0018_1818);
const WORK_COLOR: COLORREF = COLORREF(0x0030_3030);
const FRAME_COLOR: COLORREF = COLORREF(0x0060_6060);

/// 取设置面板同款分区配色（与覆盖层一致）；编号显示跟随设置。
pub(crate) fn style_from(settings: &Settings) -> ZoneStyle {
    zone_style(settings, 96)
}

/// 按目标工作区尺寸合成的显示器几何（原点 (0,0)，只用于预览换算）。
fn preview_monitor(work: &TargetMonitor) -> MonitorGeom {
    let w = work.work_w.max(1);
    let h = work.work_h.max(1);
    MonitorGeom {
        handle: 0,
        monitor: Monitor {
            monitor: "PREVIEW".to_string(),
            instance: String::new(),
            number: 0,
            serial: String::new(),
            virtual_desktop: String::new(),
            device_name: "PREVIEW".to_string(),
            width: w,
            height: h,
            primary: true,
        },
        work: RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        },
        dpi: 96,
    }
}

/// 把布局换算成预览工作区坐标系里的分区矩形（与本体同一套 `zones::zones_for`，含间距）。
pub(crate) fn preview_zones(layout: &EditorLayout, work: &TargetMonitor) -> Vec<PixelZone> {
    // 画布布局直接用编辑器内存中的分区，拖动时实时反映最新位置（不读盘）
    if let Some(canvas) = &layout.canvas {
        return canvas::preview_zones(canvas, work.work_w, work.work_h);
    }
    let applied = AppliedLayout {
        uuid: layout.uuid.clone(),
        layout_type: "custom".to_string(),
        show_spacing: layout.show_spacing,
        spacing: layout.spacing,
        zone_count: 1,
        sensitivity_radius: layout.sensitivity_radius,
    };
    // 网格布局用内存中的行列百分比与单元格表，拖动边线时实时反映（不读盘）
    if let Some(grid) = &layout.grid {
        let normalized = zones_from_grid(&grid.row_percent, &grid.col_percent, &grid.cell_map);
        return zones::zones_for_normalized(&preview_monitor(work), &applied, &normalized);
    }
    zones::zones_for(&preview_monitor(work), &applied)
}

/// 工作区在预览框内的落点：等比缩放并居中（比例不同时留黑边）。
pub(crate) fn work_rect_in(bounds: RECT, work_w: i32, work_h: i32) -> RECT {
    let bw = (bounds.right - bounds.left).max(1);
    let bh = (bounds.bottom - bounds.top).max(1);
    let ww = work_w.max(1) as f64;
    let wh = work_h.max(1) as f64;
    let scale = (bw as f64 / ww).min(bh as f64 / wh);
    let w = (ww * scale).round().max(1.0) as i32;
    let h = (wh * scale).round().max(1.0) as i32;
    let x = bounds.left + (bw - w) / 2;
    let y = bounds.top + (bh - h) / 2;
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

/// 工作区像素分区 → 预览框内矩形（按工作区到预览框的比例线性缩放）。
pub(crate) fn scaled(zones: &[PixelZone], work_rect: RECT, work_w: i32, work_h: i32) -> Vec<RECT> {
    let ww = work_w.max(1) as f32;
    let wh = work_h.max(1) as f32;
    let sx = (work_rect.right - work_rect.left) as f32 / ww;
    let sy = (work_rect.bottom - work_rect.top) as f32 / wh;
    zones
        .iter()
        .map(|zone| RECT {
            left: work_rect.left + (zone.rect.left as f32 * sx).round() as i32,
            top: work_rect.top + (zone.rect.top as f32 * sy).round() as i32,
            right: work_rect.left + (zone.rect.right as f32 * sx).round() as i32,
            bottom: work_rect.top + (zone.rect.bottom as f32 * sy).round() as i32,
        })
        .collect()
}

/// 预览分区编号字号（像素高）：按每个分区实际尺寸与标签位数统一取能放下的最大值，
/// 避免横屏多列布局缩到竖屏预览后编号压到分区边框；分区过小时返回 `None`（不画编号）。
pub(crate) fn label_px(rects: &[RECT]) -> Option<u32> {
    const MIN_PX: i32 = 8;
    const MAX_PX: i32 = 27;
    if rects.is_empty() {
        return None;
    }
    let mut fit = MAX_PX;
    for (index, rect) in rects.iter().enumerate() {
        let inner_w = (rect.right - rect.left - 2).max(0);
        let inner_h = (rect.bottom - rect.top - 2).max(0);
        let digits = (index + 1).to_string().len() as i32;
        // 粗体数字宽度约 0.62 倍字号，按位数取整估算可容纳的最大字号
        let by_width = inner_w * 100 / (62 * digits);
        fit = fit.min(by_width.min(inner_h));
    }
    (fit >= MIN_PX).then_some(fit as u32)
}

/// 目标像素字号 → `paint_zones` 使用的 DPI（其字体固定 20 磅，像素高 = round(20 * dpi / 72)）。
fn font_dpi(px: u32) -> u32 {
    ((px as f32 * 72.0 / 20.0).round() as u32).max(1)
}

/// 画预览：留白底色 → 工作区底板 → 分区（复用覆盖层 `paint_zones`）→ 网格选区高亮框。
pub(crate) fn paint(
    hdc: HDC,
    bounds: RECT,
    layout: &EditorLayout,
    work: &TargetMonitor,
    style: &ZoneStyle,
    selection: Option<RECT>,
) {
    fill(hdc, bounds, BG_COLOR);
    let work_rect = work_rect_in(bounds, work.work_w, work.work_h);
    fill(hdc, work_rect, WORK_COLOR);
    let zones = preview_zones(layout, work);
    let rects = scaled(&zones, work_rect, work.work_w, work.work_h);
    let mut draw_style = style.clone();
    if draw_style.show_number {
        match label_px(&rects) {
            Some(px) => draw_style.dpi = font_dpi(px),
            None => draw_style.show_number = false,
        }
    }
    paint_zones(hdc, &rects, &[], &draw_style);
    if let Some(sel) = selection {
        draw_selection(hdc, sel);
    }
    let border = unsafe { CreateSolidBrush(FRAME_COLOR) }; // SAFETY: 纯创建，失败返 NULL 时 `FrameRect` 为空操作。
    unsafe {
        // SAFETY: `border` 为本帧独占、未选入任何 DC，描边后立即释放一次。
        FrameRect(hdc, &work_rect, border);
        let _ = DeleteObject(border.into());
    }
}

/// 网格选区高亮框：2px 橙色边框（外圈 + 内缩 1px 的内圈），叠在分区之上。
fn draw_selection(hdc: HDC, rect: RECT) {
    const SELECT_COLOR: COLORREF = COLORREF(0x0050_B0FF);
    let brush = unsafe { CreateSolidBrush(SELECT_COLOR) }; // SAFETY: 纯创建，失败返 NULL 时后续 `FrameRect` 为空操作。
    let inner = RECT {
        left: rect.left + 1,
        top: rect.top + 1,
        right: rect.right - 1,
        bottom: rect.bottom - 1,
    };
    unsafe {
        // SAFETY: `brush` 为本帧独占、未选入 DC，两圈描边后释放一次；`inner` 是拷贝值。
        FrameRect(hdc, &rect, brush);
        if inner.right > inner.left && inner.bottom > inner.top {
            FrameRect(hdc, &inner, brush);
        }
        let _ = DeleteObject(brush.into());
    }
}

fn fill(hdc: HDC, rect: RECT, color: COLORREF) {
    unsafe {
        // SAFETY: `fill_solid` 内部只建刷-填-删，`hdc` 由调用方保证有效。
        crate::draw_util::fill_solid(hdc, &rect, color);
    }
}

#[cfg(test)]
#[path = "editor_preview_tests.rs"]
mod tests;
