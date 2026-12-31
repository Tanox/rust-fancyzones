//! 预乘 alpha 的 CPU 高质量重采样（纯函数，零 Win32）：Catmull-Rom 双三次（a = -0.5）可分离实现。
//!
//! 坐标映射：目的像素中心 `s` 在窗口坐标 `(dx + 0.5, dy + 0.5)`，源连续坐标
//! `src = hot + (s - anchor) / scale`（`hot` 为源热点整数坐标、`anchor` 为窗口内热点锚点），
//! 源像素中心在 `k + 0.5`（源坐标以像素边为整数）。因此 `scale = 1` 且 `anchor == hot` 时
//! 逐像素恒等还原源图（无模糊）；任意倍率下源热点精确落在窗口锚点上（亚像素精度），
//! 窗口放在 `cursor - anchor` 即让热点与真实点击坐标一致。
//!
//! 滤波支撑半径 2 源像素（目的像素上为 `2 × scale`），采样落在源图外按全透明处理；
//! 结果按预乘 alpha 收口：通道 `0..=255` 且 `RGB ≤ A`。

/// 源图视图：`pixels` 为紧凑 BGRA 预乘 alpha（行距 = `width × 4`）。
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    pub(crate) pixels: &'a [u8],
    pub(crate) width: i32,
    pub(crate) height: i32,
}

/// 一次采样需要的四个源像素下标起点与权重。
struct Taps {
    first: i32,
    weights: [f32; 4],
}

/// Catmull-Rom 基函数（`a = -0.5`），`x` 为取样点到源像素中心的距离。
fn cubic(x: f32) -> f32 {
    let t = x.abs();
    if t < 1.0 {
        (1.5 * t - 2.5) * t * t + 1.0
    } else if t < 2.0 {
        ((-0.5 * t + 2.5) * t - 4.0) * t + 2.0
    } else {
        0.0
    }
}

/// 源连续坐标 `u`（已在像素中心空间）→ 四个抽头：`first` 为最左（上）像素下标。
fn taps(u: f32) -> Taps {
    let base = u.floor();
    let frac = u - base;
    Taps {
        first: base as i32 - 1,
        weights: [
            cubic(1.0 + frac),
            cubic(frac),
            cubic(1.0 - frac),
            cubic(2.0 - frac),
        ],
    }
}

/// 目的像素范围：源图 [0, len] 加 2 源像素滤波支撑映射到目的坐标，再各留 1 像素取整余量。
fn span(anchor: i32, hot: i32, src_len: i32, scale: f32, dst_len: i32) -> (i32, i32) {
    let lo = anchor as f32 + (-2.0 - hot as f32) * scale - 1.0;
    let hi = anchor as f32 + (src_len as f32 + 2.0 - hot as f32) * scale + 1.0;
    let start = (lo.floor() as i32).clamp(0, dst_len);
    let end = ((hi.ceil() as i32) + 1).clamp(0, dst_len);
    (start, end)
}

/// 竖直方向累加：把 4 个源行按权重加权求和进 `row`（源图外按全透明跳过）。
fn blend_rows(src: &Source, ty: &Taps, row: &mut [[f32; 4]]) {
    for cell in row.iter_mut() {
        *cell = [0.0; 4];
    }
    let stride = src.width as usize * 4;
    for (tap, weight) in ty.weights.iter().enumerate() {
        if *weight == 0.0 {
            continue;
        }
        let y = ty.first + tap as i32;
        if y < 0 || y >= src.height {
            continue;
        }
        let base = y as usize * stride;
        for (x, cell) in row.iter_mut().enumerate() {
            let at = base + x * 4;
            for (c, slot) in cell.iter_mut().enumerate() {
                *slot += f32::from(src.pixels[at + c]) * weight;
            }
        }
    }
}

/// 水平方向取样：把加权行按 4 个抽头求和（越界抽头按全透明贡献 0）。
fn gather(row: &[[f32; 4]], tx: &Taps) -> [f32; 4] {
    let mut acc = [0.0f32; 4];
    for (tap, weight) in tx.weights.iter().enumerate() {
        let x = tx.first + tap as i32;
        if x < 0 || x >= row.len() as i32 {
            continue;
        }
        let cell = row[x as usize];
        for (c, slot) in acc.iter_mut().enumerate() {
            *slot += cell[c] * weight;
        }
    }
    acc
}

/// 收口：四舍五入并钳到合法预乘范围（`0..=255` 且 `RGB ≤ A`）。
fn clamp_px(value: [f32; 4]) -> [u8; 4] {
    let a = value[3].round().clamp(0.0, 255.0) as u8;
    let mut out = [0u8; 4];
    for (i, slot) in out.iter_mut().enumerate().take(3) {
        *slot = (value[i].round().clamp(0.0, 255.0) as u8).min(a);
    }
    out[3] = a;
    out
}

/// 预乘 alpha 的 over 合成：`dst = src + dst × (1 - src_a)`。
pub(crate) fn over(dst: &mut [u8], src: [u8; 4]) {
    let sa = u32::from(src[3]);
    if sa == 0 {
        return;
    }
    let keep = 255 - sa;
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        let blended = u32::from(*s) + u32::from(*d) * keep / 255;
        *d = blended.min(255) as u8;
    }
}

/// 把源图按连续映射重采样并 over 合成到目的画布（单测入口；逐帧合成走带缓冲的 `_with` 版本）。
/// `dst` 为 `dst_size` 指定尺寸的预乘 BGRA 缓冲（行距紧凑）；参数非法或缓冲过小时直接返回。
#[cfg(test)]
pub(crate) fn resample_over(
    src: &Source,
    hot: (i32, i32),
    anchor: (i32, i32),
    scale: f32,
    dst: &mut [u8],
    dst_size: (i32, i32),
) {
    let mut row = Vec::new();
    resample_over_with(src, hot, anchor, scale, dst, dst_size, &mut row);
}

/// 同 `resample_over`，但把竖直方向的中间行缓冲交给调用方复用（逐帧合成时避免重复分配）。
/// `row` 会被调整到源图宽度；旧内容每次采样前都会清零，无需调用方预处理。
pub(crate) fn resample_over_with(
    src: &Source,
    hot: (i32, i32),
    anchor: (i32, i32),
    scale: f32,
    dst: &mut [u8],
    dst_size: (i32, i32),
    row: &mut Vec<[f32; 4]>,
) {
    let (dst_w, dst_h) = dst_size;
    // NaN 倍率同样视为非法参数（`scale > 0.0` 为假时直接返回，避免后续坐标换算出 NaN）
    if scale.is_nan()
        || scale <= 0.0
        || src.width <= 0
        || src.height <= 0
        || dst_w <= 0
        || dst_h <= 0
    {
        return;
    }
    if src.pixels.len() < (src.width as usize) * (src.height as usize) * 4 {
        return;
    }
    if dst.len() < (dst_w as usize) * (dst_h as usize) * 4 {
        return;
    }
    let (dx0, dx1) = span(anchor.0, hot.0, src.width, scale, dst_w);
    let (dy0, dy1) = span(anchor.1, hot.1, src.height, scale, dst_h);
    if dx0 >= dx1 || dy0 >= dy1 {
        return;
    }
    // 竖直方向的中间结果（一行源宽，四个浮点通道）
    row.resize(src.width as usize, [0.0f32; 4]);
    let stride = dst_w as usize * 4;
    for dy in dy0..dy1 {
        let v = hot.1 as f32 + (dy as f32 + 0.5 - anchor.1 as f32) / scale - 0.5;
        blend_rows(src, &taps(v), row);
        let dst_row = dy as usize * stride;
        for dx in dx0..dx1 {
            let u = hot.0 as f32 + (dx as f32 + 0.5 - anchor.0 as f32) / scale - 0.5;
            let px = clamp_px(gather(row, &taps(u)));
            let at = dst_row + dx as usize * 4;
            over(&mut dst[at..at + 4], px);
        }
    }
}

#[cfg(test)]
#[path = "find_mouse_scale_edge_tests.rs"]
mod edge_tests;
#[cfg(test)]
#[path = "find_mouse_scale_tests.rs"]
mod tests;
