//! 探针①：覆盖层高亮的像素级校验。
//! 在离屏 DIB 上用真实绘制代码渲染分区，再按像素采样：
//! 光标命中分区应为高亮色、其余分区应为底色、分区间隙应为色键底色。

use windows::Win32::Foundation::{COLORREF, POINT, RECT};

use crate::fzcore::overlay_render::{rgb, KEY_COLOR};
use crate::fzcore::settings::Settings;
use crate::fzcore::zones::{self, PixelZone};

use super::canvas::Canvas;
use super::{probe_layout, probe_style, synthetic_monitor, ProbeResult};

/// 探针用工作区（原点对齐，便于像素坐标与屏幕坐标一致）。
const WORK: RECT = RECT {
    left: 0,
    top: 0,
    right: 1600,
    bottom: 900,
};

/// 分区矩形中心点。
fn center(zone: &PixelZone) -> POINT {
    POINT {
        x: (zone.rect.left + zone.rect.right) / 2,
        y: (zone.rect.top + zone.rect.bottom) / 2,
    }
}

/// 采样像素并与期望色比较。
pub(super) fn expect_color(canvas: &Canvas, at: POINT, want: COLORREF) -> bool {
    canvas.pixel(at.x, at.y) == Some(want.0)
}

/// 分区矩形列表（供绘制使用）。
fn rects(list: &[PixelZone]) -> Vec<RECT> {
    list.iter().map(|zone| zone.rect).collect()
}

/// 高亮跟随光标：逐分区把光标放到该分区内，按命中结果渲染后核对像素。
fn highlight_follows_cursor(settings: &Settings) -> ProbeResult {
    let monitor = synthetic_monitor(WORK);
    let layout = probe_layout(8, true);
    let list = zones::zones_for(&monitor, &layout);
    let style = probe_style(settings);
    let want_highlight = rgb(settings.zone_highlight_color);
    let want_zone = rgb(settings.zone_color);
    let mut detail = String::new();
    let mut ok = true;
    for zone in &list {
        let hit = zones::zone_at(&list, center(zone), layout.sensitivity_radius, 0);
        if hit != Some(zone.id) {
            ok = false;
            detail.push_str(&format!(
                "分区{} 命中 {:?} 期望 Some({}); ",
                zone.id, hit, zone.id
            ));
            continue;
        }
        let Some(canvas) = Canvas::new(WORK.right, WORK.bottom) else {
            return ProbeResult {
                name: "覆盖层高亮跟随光标",
                ok: false,
                detail: "无法创建离屏画布".to_string(),
            };
        };
        canvas.fill_key_color();
        canvas.paint(&rects(&list), &[zone.id], &style);
        if !expect_color(&canvas, center(zone), want_highlight) {
            ok = false;
            detail.push_str(&format!("分区{} 高亮像素不符; ", zone.id));
        }
        for other in &list {
            if other.id == zone.id {
                continue;
            }
            if !expect_color(&canvas, center(other), want_zone) {
                ok = false;
                detail.push_str(&format!("分区{} 底色像素不符; ", other.id));
            }
        }
    }
    ProbeResult {
        name: "覆盖层高亮跟随光标",
        ok,
        detail: if detail.is_empty() {
            format!("{} 个分区的高亮/底色像素全部符合", list.len())
        } else {
            detail
        },
    }
}

/// 色键底色：分区之间的间隙应保持色键色（覆盖层用它抠透明）。
fn gap_keeps_key_color(settings: &Settings) -> ProbeResult {
    let monitor = synthetic_monitor(WORK);
    let layout = probe_layout(8, true);
    let list = zones::zones_for(&monitor, &layout);
    let style = probe_style(settings);
    let Some(canvas) = Canvas::new(WORK.right, WORK.bottom) else {
        return ProbeResult {
            name: "分区间隙保持色键底色",
            ok: false,
            detail: "无法创建离屏画布".to_string(),
        };
    };
    canvas.fill_key_color();
    canvas.paint(&rects(&list), &[], &style);
    let mut detail = String::new();
    let mut ok = true;
    for pair in list.windows(2) {
        let gap_x = (pair[0].rect.right + pair[1].rect.left) / 2;
        let y = (pair[0].rect.top + pair[0].rect.bottom) / 2;
        if !expect_color(&canvas, POINT { x: gap_x, y }, KEY_COLOR) {
            ok = false;
            detail.push_str(&format!("分区{}与{}之间非色键色; ", pair[0].id, pair[1].id));
        }
    }
    ProbeResult {
        name: "分区间隙保持色键底色",
        ok,
        detail: if detail.is_empty() {
            format!("{} 处间隙均为色键色", list.len().saturating_sub(1))
        } else {
            detail
        },
    }
}

/// 探针①的全部检查项。
pub(super) fn checks() -> Vec<ProbeResult> {
    let settings = Settings::default();
    vec![
        highlight_follows_cursor(&settings),
        gap_keeps_key_color(&settings),
    ]
}
