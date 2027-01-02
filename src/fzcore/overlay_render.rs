//! 覆盖层绘制原语：色键、颜色换算与分区绘制。
//! 真实覆盖层窗口（`overlay_paint`）与离屏像素探针（`probe_paint`）共用同一段绘制代码，
//! 保证探针采样的颜色与屏幕上看到的一致。

use std::collections::HashSet;

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

use crate::draw_util::{cached_font_face, ZONE_FONT_FACE};
use crate::fzcore::settings::Settings;
use crate::fzcore::system_theme;
use crate::fzcore::zones::PixelZone;

/// 抠透明用的色键（洋红，正常分区配色不会用到）。
pub(crate) const KEY_COLOR: COLORREF = COLORREF(0x00FF_00FF);

/// 一次绘制需要的颜色与显示选项（窗口绘制与离屏探针共用）。
#[derive(Clone, PartialEq)]
pub(crate) struct ZoneStyle {
    pub(crate) zone_color: COLORREF,
    pub(crate) border_color: COLORREF,
    pub(crate) highlight_color: COLORREF,
    pub(crate) number_color: COLORREF,
    pub(crate) show_number: bool,
    pub(crate) dpi: u32,
}

/// `#RRGGBB` 分量 → GDI `COLORREF`（`0x00BBGGRR`，与 `GetPixel` 返回值同序）。
pub(crate) fn rgb(color: (u8, u8, u8)) -> COLORREF {
    COLORREF(color.0 as u32 | ((color.1 as u32) << 8) | ((color.2 as u32) << 16))
}

/// 统一的分区样式入口：高对比度主题开启时优先取系统高对比度配色（保可读性）；
/// 否则 `fancyzones_systemTheme` 为真取系统强调色/背景色
/// （对齐上游 `Colors::GetZoneColors`），最后取设置面板配色。
pub(crate) fn zone_style(settings: &Settings, dpi: u32) -> ZoneStyle {
    if let Some(colors) = system_theme::high_contrast_colors() {
        return ZoneStyle {
            zone_color: rgb(colors.fill),
            border_color: rgb(colors.border),
            highlight_color: rgb(colors.highlight),
            number_color: rgb(colors.number),
            show_number: settings.show_zone_number,
            dpi,
        };
    }
    if settings.system_theme {
        let (accent, background) = system_theme::accent_and_background();
        let number = if background == (0, 0, 0) {
            (255, 255, 255)
        } else {
            (0, 0, 0)
        };
        ZoneStyle {
            zone_color: rgb(background),
            border_color: rgb(accent),
            highlight_color: rgb(accent),
            number_color: rgb(number),
            show_number: settings.show_zone_number,
            dpi,
        }
    } else {
        ZoneStyle {
            zone_color: rgb(settings.zone_color),
            border_color: rgb(settings.zone_border_color),
            highlight_color: rgb(settings.zone_highlight_color),
            number_color: rgb(settings.zone_number_color),
            show_number: settings.show_zone_number,
            dpi,
        }
    }
}

/// 屏幕坐标的分区矩形 → 覆盖层窗口客户区坐标（窗口原点 = 工作区左上角）。
/// 工作区原点非 (0,0)（副屏、顶部/左侧任务栏）时，必须减去 work 原点再绘制。
pub(crate) fn client_rects(work: RECT, zones: &[PixelZone]) -> Vec<RECT> {
    zones
        .iter()
        .map(|zone| RECT {
            left: zone.rect.left - work.left,
            top: zone.rect.top - work.top,
            right: zone.rect.right - work.left,
            bottom: zone.rect.bottom - work.top,
        })
        .collect()
}

/// 把分区底色/边框/编号画到任意 DC（窗口绘制与离屏像素探针共用同一段代码）。
pub(crate) fn paint_zones(hdc: HDC, zones: &[RECT], highlighted: &[usize], style: &ZoneStyle) {
    // 覆盖层按显示器 DPI（≥96）；编辑器预览会传更小的 DPI 以缩小区块编号。
    // 字体按 DPI 缓存复用（进程内不删），避免每帧 CreateFontIndirectW + DeleteObject。
    let font = cached_font_face(ZONE_FONT_FACE, 20.0, true, style.dpi.max(1));
    // 高亮索引先转集合：分区多时每个分区 O(1) 命中
    let active: HashSet<usize> = highlighted.iter().copied().collect();
    // SAFETY: `hdc` 由覆盖层/编辑器预览的 `WM_PAINT` 传入，本帧内一直有效；三支刷子与
    // 字体都在同一块里创建并 `DeleteObject`（字体由 `cached_font_face` 缓存、进程内不删）。
    unsafe {
        // 三种颜色各建一次刷子，循环内复用，最后统一释放（原来每个分区每帧建/删 2 个刷子）
        let highlight_brush = CreateSolidBrush(style.highlight_color);
        let zone_brush = CreateSolidBrush(style.zone_color);
        let border = CreateSolidBrush(style.border_color);
        for (index, zone) in zones.iter().enumerate() {
            let brush = if active.contains(&index) {
                highlight_brush
            } else {
                zone_brush
            };
            if !brush.is_invalid() {
                FillRect(hdc, zone, brush);
            }
            if !border.is_invalid() {
                FrameRect(hdc, zone, border);
            }
            if style.show_number {
                let mut label: Vec<u16> = (index + 1).to_string().encode_utf16().collect();
                let mut area = *zone;
                let _ = SetBkMode(hdc, TRANSPARENT);
                let _ = SetTextColor(hdc, style.number_color);
                let old = SelectObject(hdc, font.into());
                DrawTextW(
                    hdc,
                    &mut label,
                    &mut area,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                SelectObject(hdc, old);
            }
        }
        let _ = DeleteObject(highlight_brush.into());
        let _ = DeleteObject(zone_brush.into());
        let _ = DeleteObject(border.into());
    }
}

#[cfg(test)]
#[path = "overlay_render_tests.rs"]
mod tests;
