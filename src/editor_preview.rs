//! 编辑器分区预览：按目标显示器工作区等比缩放，分区换算复用本体 `zones::zones_for`
//! （同一套几何解析与间距规则），绘制复用覆盖层 `overlay_render::paint_zones`。

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

use crate::fzcore::applied::AppliedLayout;
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::overlay_render::{paint_zones, rgb, ZoneStyle};
use crate::fzcore::settings::Settings;
use crate::fzcore::zones::{self, PixelZone};
use crate::monitors::Monitor;

use super::data::EditorLayout;
use super::params::TargetMonitor;

/// 预览区留白底色、工作区底板色与工作区边框色。
pub(crate) const BG_COLOR: COLORREF = COLORREF(0x0018_1818);
const WORK_COLOR: COLORREF = COLORREF(0x0030_3030);
const FRAME_COLOR: COLORREF = COLORREF(0x0060_6060);

/// 取设置面板同款分区配色（与覆盖层一致）；编号显示跟随设置。
pub(crate) fn style_from(settings: &Settings) -> ZoneStyle {
    ZoneStyle {
        zone_color: rgb(settings.zone_color),
        border_color: rgb(settings.zone_border_color),
        highlight_color: rgb(settings.zone_highlight_color),
        number_color: rgb(settings.zone_number_color),
        show_number: settings.show_zone_number,
        dpi: 96,
    }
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
    let applied = AppliedLayout {
        uuid: layout.uuid.clone(),
        layout_type: "custom".to_string(),
        show_spacing: layout.show_spacing,
        spacing: layout.spacing,
        zone_count: 1,
        sensitivity_radius: layout.sensitivity_radius,
    };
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

/// 画预览：留白底色 → 工作区底板 → 分区（复用覆盖层 `paint_zones`）。
pub(crate) fn paint(
    hdc: HDC,
    bounds: RECT,
    layout: &EditorLayout,
    work: &TargetMonitor,
    style: &ZoneStyle,
) {
    fill(hdc, bounds, BG_COLOR);
    let work_rect = work_rect_in(bounds, work.work_w, work.work_h);
    fill(hdc, work_rect, WORK_COLOR);
    let zones = preview_zones(layout, work);
    let rects = scaled(&zones, work_rect, work.work_w, work.work_h);
    paint_zones(hdc, &rects, &[], style);
    let border = unsafe { CreateSolidBrush(FRAME_COLOR) };
    unsafe {
        FrameRect(hdc, &work_rect, border);
        let _ = DeleteObject(border.into());
    }
}

fn fill(hdc: HDC, rect: RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &rect, brush);
        let _ = DeleteObject(brush.into());
    }
}

#[cfg(test)]
#[path = "editor_preview_tests.rs"]
mod tests;
