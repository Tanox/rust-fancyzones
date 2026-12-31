//! 几何与光晕纯函数的单测：热点对齐、窗口容纳整个光晕（含负坐标与高 DPI）、光晕强度端点。

use super::super::anim::{MAX_SCALE, RENDER_SCALE};
use super::*;

#[test]
fn hotspot_sits_on_anchor_and_moves_with_cursor() {
    // 箭头光标热点在左上角 (0,0)：窗口左上角应正好贴着光标，光标点落在窗口锚点
    let geo = geometry((900, 500), (32, 32), (0, 0), MAX_SCALE, 96);
    assert_eq!(900 - geo.x, geo.anchor_x);
    assert_eq!(500 - geo.y, geo.anchor_y);
    let p1 = placement(&geo, (32, 32), (0, 0), 1.0);
    assert_eq!((p1.x, p1.y), (geo.anchor_x, geo.anchor_y));
    assert_eq!((p1.width, p1.height), (32, 32));
    // 放大到目标倍率：热点仍在锚点上，尺寸按倍率放大
    let p2 = placement(&geo, (32, 32), (0, 0), MAX_SCALE);
    assert_eq!((p2.x, p2.y), (geo.anchor_x, geo.anchor_y));
    let expect = (32.0 * MAX_SCALE).round() as i32;
    assert_eq!((p2.width, p2.height), (expect, expect));
}

#[test]
fn negative_virtual_screen_coordinates_are_preserved() {
    // 左侧/上方副显示器：光标点坐标为负，窗口坐标同样为负（不能用无符号运算）
    let geo = geometry((-380, -40), (32, 32), (4, 4), MAX_SCALE, 96);
    assert!(geo.x < -380 && geo.y < -40);
    assert_eq!(-380 - geo.x, geo.anchor_x);
    assert_eq!(-40 - geo.y, geo.anchor_y);
    assert!(geo.width > 0 && geo.height > 0);
}

#[test]
fn window_contains_icon_and_whole_halo_at_full_scale() {
    let cases = [
        ((32, 32), (0, 0), 96),
        ((32, 32), (15, 15), 144),
        ((48, 48), (5, 4), 120),
        ((16, 16), (0, 0), 96),
        ((64, 64), (32, 32), 192),
    ];
    for (icon, hot, dpi) in cases {
        let geo = geometry((1200, 700), icon, hot, RENDER_SCALE, dpi);
        let p = placement(&geo, icon, hot, RENDER_SCALE);
        assert!(p.x >= 0 && p.y >= 0, "{icon:?}@{dpi} 图标越出窗口左上");
        assert!(
            p.x + p.width <= geo.width && p.y + p.height <= geo.height,
            "{icon:?}@{dpi} 图标越出窗口边界"
        );
        let cx = p.x as f32 + p.width as f32 / 2.0;
        let cy = p.y as f32 + p.height as f32 / 2.0;
        let r = halo_radius(p.width, p.height);
        assert!(
            cx - r >= 0.0 && cy - r >= 0.0,
            "{icon:?}@{dpi} 光晕越出左上: {cx},{cy} r={r}"
        );
        assert!(
            cx + r <= geo.width as f32 && cy + r <= geo.height as f32,
            "{icon:?}@{dpi} 光晕越出右下: {cx},{cy} r={r} 窗口 {}x{}",
            geo.width,
            geo.height
        );
    }
}

#[test]
fn dpi_scales_margin_only() {
    // 图标本身按实际像素取图（已随 DPI 变大），这里只验证留白随 DPI 增长
    let lo = geometry((0, 0), (32, 32), (0, 0), MAX_SCALE, 96);
    let hi = geometry((0, 0), (32, 32), (0, 0), MAX_SCALE, 192);
    assert!(hi.width > lo.width && hi.height > lo.height);
}

#[test]
fn window_contains_resample_filter_support_at_any_zoom_and_dpi() {
    // 双三次滤波支撑 = 源图外扩 2 源像素 × 倍率：窗口留白必须容纳，否则放大边缘会被窗口硬切
    let icons = [(16, 16), (32, 32), (48, 48), (64, 64)];
    for icon in icons {
        let hots = [(0, 0), (icon.0 / 2, icon.1 / 2), (icon.0, icon.1)];
        for hot in hots {
            for dpi in [96u32, 144, 192, 240] {
                for zoom in [1.0f32, 1.5, 2.4, 3.5, 5.0] {
                    // 最坏情形：回弹过冲后的倍率不超过预留倍率
                    let render = super::super::timing::render_scale(zoom);
                    let geo = geometry((1000, 800), icon, hot, render, dpi);
                    let left = geo.anchor_x as f32 - (hot.0 as f32 + 2.0) * render;
                    let right = geo.anchor_x as f32 + (icon.0 as f32 + 2.0 - hot.0 as f32) * render;
                    let top = geo.anchor_y as f32 - (hot.1 as f32 + 2.0) * render;
                    let bottom =
                        geo.anchor_y as f32 + (icon.1 as f32 + 2.0 - hot.1 as f32) * render;
                    let case = format!("{icon:?}@{hot:?} dpi={dpi} zoom={zoom}");
                    assert!(left >= 0.0, "{case} 左支撑越出窗口: {left}");
                    assert!(top >= 0.0, "{case} 上支撑越出窗口: {top}");
                    assert!(
                        right <= geo.width as f32,
                        "{case} 右支撑越出窗口: {right} > {}",
                        geo.width
                    );
                    assert!(
                        bottom <= geo.height as f32,
                        "{case} 下支撑越出窗口: {bottom} > {}",
                        geo.height
                    );
                }
            }
        }
    }
}

#[test]
fn halo_fades_to_zero_at_both_ends() {
    // 中心：只留深色阴影，浅色光带为 0
    let (dark, light) = halo_layers(0.0);
    assert!(dark > 0.2 && light < 1e-6);
    // 外缘与越界：完全透明
    assert_eq!(halo_layers(1.0), (0.0, 0.0));
    assert_eq!(halo_layers(1.5), (0.0, 0.0));
    assert_eq!(halo_layers(-0.2), (0.0, 0.0));
    // 中段：浅色光带取峰值
    let (_, light_mid) = halo_layers(0.5);
    assert!(light_mid > 0.25);
    // 深色阴影全程单调下降；浅色光带在 0.5 之后单调下降（外缘收尾无硬边）
    let mut prev_dark = f32::MAX;
    for i in 0..=100 {
        let (d, _) = halo_layers(i as f32 / 100.0);
        assert!(
            d <= prev_dark + 1e-6,
            "深色阴影在 t={} 处回升",
            i as f32 / 100.0
        );
        prev_dark = d;
    }
    let mut prev_light = f32::MAX;
    for i in 50..=100 {
        let (_, l) = halo_layers(i as f32 / 100.0);
        assert!(
            l <= prev_light + 1e-6,
            "浅色光带在 t={} 处回升",
            i as f32 / 100.0
        );
        prev_light = l;
    }
    // 越界处像素全透明（不污染画布）
    assert_eq!(halo_pixel(1.0), [0, 0, 0, 0]);
    // 浅色层是预乘的：RGB 等于 alpha 的白色亮度，且总 alpha 不超过 255
    let px = halo_pixel(0.5);
    assert_eq!(px[0], px[1]);
    assert_eq!(px[1], px[2]);
    assert!(px[3] > px[0], "总 alpha 应大于浅色层的白色亮度");
}
