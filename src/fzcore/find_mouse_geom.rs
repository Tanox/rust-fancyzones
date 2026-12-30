//! 放大指针的几何与光晕配色（纯函数，供绘制与单测共用）：
//! 覆盖层窗口按最大倍率预留整块绘制区，光标热点始终贴在窗口的锚点上，
//! 指针从指尖原地长大；光晕分「深色阴影 + 浅色光带」两层，深浅背景都看得见。

/// 覆盖层窗口的屏幕几何：`x/y` 为窗口左上角（虚拟屏坐标，可负，多显示器时常见），
/// `anchor_*` 为光标热点在窗口内的坐标。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub anchor_x: i32,
    pub anchor_y: i32,
}

/// 某一帧里图标在窗口内的位置与像素尺寸。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// 光晕半径相对当前帧图标边长的比例。
const HALO_RATIO: f32 = 0.72;
/// 窗口留白相对最大放大边长的比例：须大于 `HALO_RATIO - 0.5`，否则光晕外缘会被窗口硬切。
const MARGIN_RATIO: f32 = 0.24;
/// 留白的最小逻辑像素（按 DPI 缩放），保证小图标（16px）也有足够的光晕余地。
const MARGIN_LOGICAL: f32 = 6.0;
/// 深色阴影与浅色光晕的峰值强度：整体克制，不刺眼。
const DARK_PEAK: f32 = 0.34;
const LIGHT_PEAK: f32 = 0.30;

/// 计算覆盖层窗口几何：按 `max_scale` 预留整段动画（含回弹）的最大面子，热点落在 `cursor` 上。
/// 坐标是虚拟屏坐标（可为负）；窗口超出显示器边界的部分由系统裁剪，不影响绘制。
pub(crate) fn geometry(
    cursor: (i32, i32),
    icon: (i32, i32),
    hotspot: (i32, i32),
    max_scale: f32,
    dpi: u32,
) -> Geometry {
    let (iw, ih) = (icon.0.max(1), icon.1.max(1));
    let (hx, hy) = (hotspot.0.clamp(0, iw), hotspot.1.clamp(0, ih));
    let scale = max_scale.max(MIN_SCALE_GUARD);
    let dpi_scale = crate::draw_util::dpi_scale(dpi.max(96));
    let margin =
        (MARGIN_RATIO * iw.max(ih) as f32 * scale + MARGIN_LOGICAL * dpi_scale).ceil() as i32;
    let left = (hx as f32 * scale).ceil() as i32 + margin;
    let right = ((iw - hx) as f32 * scale).ceil() as i32 + margin;
    let top = (hy as f32 * scale).ceil() as i32 + margin;
    let bottom = ((ih - hy) as f32 * scale).ceil() as i32 + margin;
    Geometry {
        x: cursor.0 - left,
        y: cursor.1 - top,
        width: left + right,
        height: top + bottom,
        anchor_x: left,
        anchor_y: top,
    }
}

/// 倍率下限的保护值（几何计算不允许缩到比原图还小）。
const MIN_SCALE_GUARD: f32 = 1.0;

/// 某一帧的图标落位：尺寸按倍率取整，热点对齐窗口锚点（指尖不动，图形向四周长大）。
pub(crate) fn placement(
    geo: &Geometry,
    icon: (i32, i32),
    hotspot: (i32, i32),
    scale: f32,
) -> Placement {
    let scale = scale.max(0.0);
    let width = ((icon.0.max(1) as f32) * scale).round().max(1.0) as i32;
    let height = ((icon.1.max(1) as f32) * scale).round().max(1.0) as i32;
    Placement {
        x: geo.anchor_x - (hotspot.0 as f32 * scale).round() as i32,
        y: geo.anchor_y - (hotspot.1 as f32 * scale).round() as i32,
        width,
        height,
    }
}

/// 光晕半径（像素）：随当前帧的图标尺寸变化，保证放大过程中光晕与指针同步。
pub(crate) fn halo_radius(width: i32, height: i32) -> f32 {
    HALO_RATIO * width.max(height) as f32
}

/// 光晕两层强度（0..=1）：`t` 为像素到光晕中心的归一化距离（0 中心、1 外缘）。
/// 返回 (深色阴影, 浅色光带)：阴影贴着中心勾出浅背景上的轮廓；光带在 `t≈0.5` 最亮，
/// 让深色背景上也有柔光。两端导数为 0，过渡没有硬边。
pub(crate) fn halo_layers(t: f32) -> (f32, f32) {
    if !(0.0..1.0).contains(&t) {
        return (0.0, 0.0);
    }
    let k = 1.0 - t;
    let dark = DARK_PEAK * k * k;
    let band = 4.0 * k * (1.0 - k);
    let light = LIGHT_PEAK * band * band;
    (dark, light)
}

/// 光晕像素（预乘 alpha 的 BGRA，整体不透明度为 1）：浅色层压在深色层之上。
pub(crate) fn halo_pixel(t: f32) -> [u8; 4] {
    let (dark, light) = halo_layers(t);
    let alpha = light + dark * (1.0 - light);
    let white = (light * 255.0).round().clamp(0.0, 255.0) as u8;
    let a = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
    [white, white, white, a]
}

#[cfg(test)]
#[path = "find_mouse_geom_tests.rs"]
mod tests;
