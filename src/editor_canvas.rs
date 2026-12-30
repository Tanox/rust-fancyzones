//! 画布布局编辑模型：参考坐标分区列表（`info.ref-width` / `ref-height` / `zones`）解析、
//! 命中判定、移动/缩放/新增/删除的纯逻辑（对齐上游 `CanvasLayoutModel` 的自由矩形模型）。

use serde_json::Value;
use windows::Win32::Foundation::RECT;

use crate::fzcore::zones::PixelZone;
use crate::json_util::number;

/// 画布上的一个分区（参考坐标，与原文件 `zones` 字段一致）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CanvasZone {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) w: i32,
    pub(crate) h: i32,
}

/// 画布布局的参考尺寸与分区列表。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CanvasInfo {
    pub(crate) ref_w: i32,
    pub(crate) ref_h: i32,
    pub(crate) zones: Vec<CanvasZone>,
}

/// 解析 `info` 对象为画布模型；参考尺寸缺失时取分区最大外延，仍不合法返回 None。
pub(crate) fn parse(info: &Value) -> Option<CanvasInfo> {
    let raw: Vec<CanvasZone> = info
        .get("zones")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|zone| {
                    let x = number(zone.get("X").or_else(|| zone.get("x")), 0);
                    let y = number(zone.get("Y").or_else(|| zone.get("y")), 0);
                    let w = number(zone.get("width"), 0);
                    let h = number(zone.get("height"), 0);
                    (w > 0 && h > 0).then_some(CanvasZone { x, y, w, h })
                })
                .collect()
        })
        .unwrap_or_default();
    if raw.is_empty() {
        return None;
    }
    let mut ref_w = number(info.get("ref-width"), 0).max(0);
    let mut ref_h = number(info.get("ref-height"), 0).max(0);
    if ref_w <= 0 {
        ref_w = raw.iter().map(|z| z.x + z.w).max().unwrap_or(0);
    }
    if ref_h <= 0 {
        ref_h = raw.iter().map(|z| z.y + z.h).max().unwrap_or(0);
    }
    if ref_w <= 0 || ref_h <= 0 {
        return None;
    }
    let zones = raw
        .into_iter()
        .map(|z| clamp_zone(z, ref_w, ref_h))
        .collect();
    Some(CanvasInfo {
        ref_w,
        ref_h,
        zones,
    })
}

/// 单个分区的最小边长（参考坐标的 5%，至少 1）。
pub(crate) fn min_span(total: i32) -> i32 {
    (total / 20).max(1)
}

/// 把分区尺寸与位置钳制在参考区域内（尺寸至少 1）。
fn clamp_zone(zone: CanvasZone, ref_w: i32, ref_h: i32) -> CanvasZone {
    let w = zone.w.clamp(1, ref_w.max(1));
    let h = zone.h.clamp(1, ref_h.max(1));
    CanvasZone {
        x: zone.x.clamp(0, (ref_w - w).max(0)),
        y: zone.y.clamp(0, (ref_h - h).max(0)),
        w,
        h,
    }
}

/// 按位移移动分区（保持尺寸，钳制在参考区域内）。
pub(crate) fn moved(origin: CanvasZone, dx: i32, dy: i32, ref_w: i32, ref_h: i32) -> CanvasZone {
    clamp_zone(
        CanvasZone {
            x: origin.x + dx,
            y: origin.y + dy,
            ..origin
        },
        ref_w,
        ref_h,
    )
}

/// 拖动右下角缩放分区：宽高不小于最小边长，右/下边界不超过参考区域。
pub(crate) fn resized(origin: CanvasZone, dx: i32, dy: i32, ref_w: i32, ref_h: i32) -> CanvasZone {
    let low_right = (origin.x + min_span(ref_w)).min(ref_w);
    let low_bottom = (origin.y + min_span(ref_h)).min(ref_h);
    let right = (origin.x + origin.w + dx).clamp(low_right, ref_w.max(low_right));
    let bottom = (origin.y + origin.h + dy).clamp(low_bottom, ref_h.max(low_bottom));
    clamp_zone(
        CanvasZone {
            x: origin.x,
            y: origin.y,
            w: right - origin.x,
            h: bottom - origin.y,
        },
        ref_w,
        ref_h,
    )
}

fn hits(zone: &CanvasZone, rx: i32, ry: i32) -> bool {
    rx >= zone.x && rx <= zone.x + zone.w && ry >= zone.y && ry <= zone.y + zone.h
}

/// 参考坐标命中的分区索引（后添加的分区在上层，优先命中）。
pub(crate) fn zone_at(info: &CanvasInfo, rx: i32, ry: i32) -> Option<usize> {
    info.zones.iter().rposition(|z| hits(z, rx, ry))
}

/// 命中的右下角缩放手柄（`radius` 为参考坐标下的手柄半径）。
pub(crate) fn handle_at(info: &CanvasInfo, rx: i32, ry: i32, radius: i32) -> Option<usize> {
    let r = radius.max(1);
    info.zones
        .iter()
        .rposition(|z| hits(z, rx, ry) && rx >= z.x + z.w - r && ry >= z.y + z.h - r)
}

/// 在光标处新增一个约 1/4 参考尺寸的分区（超出边界时钳制），返回新分区索引。
pub(crate) fn add_at(info: &mut CanvasInfo, rx: i32, ry: i32) -> usize {
    let w = (info.ref_w / 4).max(min_span(info.ref_w));
    let h = (info.ref_h / 4).max(min_span(info.ref_h));
    let zone = clamp_zone(
        CanvasZone {
            x: rx - w / 2,
            y: ry - h / 2,
            w,
            h,
        },
        info.ref_w,
        info.ref_h,
    );
    info.zones.push(zone);
    info.zones.len() - 1
}

/// 删除指定分区；至少保留一个分区（返回是否删除成功）。
pub(crate) fn remove(info: &mut CanvasInfo, index: usize) -> bool {
    if info.zones.len() <= 1 || index >= info.zones.len() {
        return false;
    }
    info.zones.remove(index);
    true
}

/// 把画布参考坐标分区换算为工作区像素矩形（与 `zones::zones_for` 的画布口径一致，不应用间距）。
pub(crate) fn preview_zones(info: &CanvasInfo, work_w: i32, work_h: i32) -> Vec<PixelZone> {
    let scale = |v: i32, total: i32, span: i32| {
        ((v as f32 / total.max(1) as f32).clamp(0.0, 1.0) * span.max(1) as f32).round() as i32
    };
    let mut zones = Vec::new();
    for z in &info.zones {
        let left = scale(z.x, info.ref_w, work_w);
        let top = scale(z.y, info.ref_h, work_h);
        let right = scale(z.x + z.w, info.ref_w, work_w);
        let bottom = scale(z.y + z.h, info.ref_h, work_h);
        if right <= left || bottom <= top {
            continue;
        }
        zones.push(PixelZone {
            id: zones.len(),
            rect: RECT {
                left,
                top,
                right,
                bottom,
            },
        });
    }
    zones
}

#[cfg(test)]
#[path = "editor_canvas_tests.rs"]
mod tests;
