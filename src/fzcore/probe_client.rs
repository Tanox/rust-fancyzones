//! 探针①补充：非零工作区原点时，屏幕坐标分区须先换算到覆盖层客户区再绘制。
//! 用副屏几何（work 原点非 0,0）走真实换算与绘制，采样客户区坐标上的像素。

use windows::Win32::Foundation::{POINT, RECT};

use crate::fzcore::overlay_render::{client_rects, rgb};
use crate::fzcore::settings::Settings;
use crate::fzcore::zones;

use super::canvas::Canvas;
use super::overlay::expect_color;
use super::{probe_layout, probe_style, synthetic_monitor, ProbeResult};

/// 非零工作区原点：工作区左上角不在屏幕 (0,0) 时，像素位置仍须与分区一致。
pub(super) fn check() -> ProbeResult {
    let settings = Settings::default();
    let name = "覆盖层客户区坐标换算";
    // 模拟主屏右侧的副屏与顶部任务栏：work 原点 (1920, 48)，尺寸 1600×900
    let work = RECT {
        left: 1920,
        top: 48,
        right: 3520,
        bottom: 948,
    };
    let monitor = synthetic_monitor(work);
    let layout = probe_layout(8, true);
    let screen = zones::zones_for(&monitor, &layout);
    let client = client_rects(work, &screen);
    let active = 1;
    if client.len() <= active {
        return ProbeResult {
            name,
            ok: false,
            detail: format!("分区数不足：{}", client.len()),
        };
    }
    let Some(canvas) = Canvas::new(work.right - work.left, work.bottom - work.top) else {
        return ProbeResult {
            name,
            ok: false,
            detail: "无法创建离屏画布".to_string(),
        };
    };
    let style = probe_style(&settings);
    canvas.fill_key_color();
    canvas.paint(&client, &[active], &style);
    let want_highlight = rgb(settings.zone_highlight_color);
    let want_zone = rgb(settings.zone_color);
    let mut detail = String::new();
    for (index, rect) in client.iter().enumerate() {
        let at = POINT {
            x: (rect.left + rect.right) / 2,
            y: (rect.top + rect.bottom) / 2,
        };
        let want = if index == active {
            want_highlight
        } else {
            want_zone
        };
        if !expect_color(&canvas, at, want) {
            detail.push_str(&format!("分区{} 客户区像素不符; ", index));
        }
    }
    ProbeResult {
        name,
        ok: detail.is_empty(),
        detail: if detail.is_empty() {
            format!(
                "work 原点 ({},{}) 下 {} 个分区像素位置正确",
                work.left,
                work.top,
                client.len()
            )
        } else {
            detail
        },
    }
}
