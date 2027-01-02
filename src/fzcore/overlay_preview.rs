//! 旋转预览覆盖层：暗色底幕 + 收缩 0.82 的窗口轮廓 + 居中的显示器内容编号徽标
//! （对齐上游 `ZonesOverlay::DrawMonitorRotationPreview`）。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

use super::{payloads, present, window_for, Payload, Preview};
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::overlay_render::{rgb, zone_style};
use crate::fzcore::rotation_numbers::{accent_color, badge_radius};
use crate::fzcore::settings::Settings;
use crate::platform;

/// 在指定显示器上显示旋转预览（窗口轮廓由屏幕坐标转客户区坐标，窗口原点 = 工作区左上角）。
pub(crate) fn show_preview(
    monitor: &MonitorGeom,
    outlines: &[RECT],
    number: usize,
    settings: &Settings,
) {
    let Some(hwnd) = window_for(monitor) else {
        return;
    };
    let local: Vec<RECT> = outlines
        .iter()
        .map(|r| RECT {
            left: r.left - monitor.work.left,
            top: r.top - monitor.work.top,
            right: r.right - monitor.work.left,
            bottom: r.bottom - monitor.work.top,
        })
        .collect();
    let payload = Payload {
        zones: Vec::new(),
        highlighted: Vec::new(),
        style: zone_style(settings, monitor.dpi),
        preview: Some(Preview {
            outlines: local,
            number,
        }),
    };
    let changed = {
        let mut map = payloads().lock().unwrap_or_else(|e| e.into_inner());
        match map.get(&(hwnd.0 as isize)) {
            Some(previous) if previous.as_ref() == &payload => false,
            _ => {
                map.insert(hwnd.0 as isize, std::sync::Arc::new(payload));
                true
            }
        }
    };
    present(hwnd, monitor, settings, changed);
}

/// 画旋转预览：底幕、窗口轮廓与编号徽标（由覆盖层窗口的 WM_PAINT 调用）。
pub(super) fn paint_preview(hdc: HDC, client: &RECT, preview: &Preview, dpi: u32) {
    // SAFETY: `hdc` 由覆盖层窗口的 `WM_PAINT` 传入（见 `overlay_paint::paint`），
    // `client` 是同一窗口的客户区；本函数只往里画，不释放 DC。
    unsafe {
        // 暗色底幕（对齐上游 0.88 alpha 黑幕，整体透明度由分层窗口控制）
        crate::draw_util::fill_solid(hdc, client, rgb((16, 16, 20)));
        paint_outlines(hdc, &preview.outlines);
        paint_badge(hdc, client, preview.number, dpi);
    }
}

/// 窗口轮廓：深色填充 + 浅色边框。
/// # Safety
///
/// `hdc` 必须是 `paint_preview` 里那块仍在使用的窗口/内存 DC。
unsafe fn paint_outlines(hdc: HDC, outlines: &[RECT]) {
    for rect in outlines {
        crate::draw_util::fill_solid(hdc, rect, rgb((32, 40, 52)));
        crate::draw_util::frame_solid(hdc, rect, rgb((200, 210, 220)));
    }
}

/// 居中的编号徽标：强调色外圈 + 深色内圆 + 白色粗体数字。
/// # Safety
///
/// 同 `paint_outlines`：`hdc` 必须是 `paint_preview` 里那块仍在使用的 DC，
/// `client` 是同一窗口的客户区。
unsafe fn paint_badge(hdc: HDC, client: &RECT, number: usize, dpi: u32) {
    let width = client.right - client.left;
    let height = client.bottom - client.top;
    let radius = badge_radius(width, height, dpi);
    let cx = client.left + width / 2;
    let cy = client.top + height / 2;
    let outer = CreateSolidBrush(rgb(accent_color(number)));
    let inner = CreateSolidBrush(rgb((24, 28, 36)));
    // GDI 资源耗尽时两个圆都画不出来，这一笔画直接跳过（不影响后续数字）
    if !outer.is_invalid() && !inner.is_invalid() {
        let old = SelectObject(hdc, outer.into());
        let ring = radius + radius / 8;
        let _ = Ellipse(hdc, cx - ring, cy - ring, cx + ring, cy + ring);
        SelectObject(hdc, inner.into());
        let _ = Ellipse(hdc, cx - radius, cy - radius, cx + radius, cy + radius);
        SelectObject(hdc, old);
    }
    let _ = DeleteObject(inner.into());
    let _ = DeleteObject(outer.into());

    // 字号：上游编号字号 ≈ 半径 × 1.15（DIP），换算成像素后按 DPI 转磅值
    let font = platform::font(
        crate::draw_util::ZONE_FONT_FACE,
        radius as f32 * 0.8625,
        dpi,
        true,
    );
    let mut label: Vec<u16> = number.to_string().encode_utf16().collect();
    let mut area = RECT {
        left: cx - radius,
        top: cy - radius,
        right: cx + radius,
        bottom: cy + radius,
    };
    let _ = SetBkMode(hdc, TRANSPARENT);
    let _ = SetTextColor(hdc, rgb((255, 255, 255)));
    // 字体建不出来时只剩两个圆圈，不把 NULL 选进 DC
    if !font.is_invalid() {
        let old_font = SelectObject(hdc, font.into());
        DrawTextW(
            hdc,
            &mut label,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(hdc, old_font);
    }
    let _ = DeleteObject(font.into());
}
