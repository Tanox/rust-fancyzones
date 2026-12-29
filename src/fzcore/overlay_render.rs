//! 覆盖层绘制原语：色键、颜色换算与分区绘制。
//! 真实覆盖层窗口（`overlay_paint`）与离屏像素探针（`probe_paint`）共用同一段绘制代码，
//! 保证探针采样的颜色与屏幕上看到的一致。

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

use crate::fzcore::zones::PixelZone;
use crate::platform;

/// 抠透明用的色键（洋红，正常分区配色不会用到）。
pub(crate) const KEY_COLOR: COLORREF = COLORREF(0x00FF_00FF);

/// 一次绘制需要的颜色与显示选项（窗口绘制与离屏探针共用）。
#[derive(Clone)]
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
    // 覆盖层按显示器 DPI（≥96）；编辑器预览会传更小的 DPI 以缩小区块编号
    let font = platform::font("Segoe UI", 20.0, style.dpi.max(1), true);
    unsafe {
        for (index, zone) in zones.iter().enumerate() {
            let active = highlighted.contains(&index);
            let brush = CreateSolidBrush(if active {
                style.highlight_color
            } else {
                style.zone_color
            });
            FillRect(hdc, zone, brush);
            let _ = DeleteObject(brush.into());
            let border = CreateSolidBrush(style.border_color);
            FrameRect(hdc, zone, border);
            let _ = DeleteObject(border.into());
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
        let _ = DeleteObject(font.into());
    }
}

#[cfg(test)]
#[path = "overlay_render_tests.rs"]
mod tests;
