//! `find_mouse_scale` 的纯函数单测：恒等还原、热点亚像素对齐、斜边抗锯齿、预乘合法性与边界安全。

use super::*;

/// 造一张 `w × h` 的源图：`f(x, y)` 给出该像素的 BGRA（预乘 alpha）。
fn source(w: i32, h: i32, f: impl Fn(i32, i32) -> [u8; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    (0..h).for_each(|y| (0..w).for_each(|x| out.extend_from_slice(&f(x, y))));
    out
}

fn view(pixels: &[u8], w: i32, h: i32) -> Source<'_> {
    Source {
        pixels,
        width: w,
        height: h,
    }
}

fn alpha_at(dst: &[u8], dst_w: i32, x: i32, y: i32) -> u8 {
    dst[(y as usize * dst_w as usize + x as usize) * 4 + 3]
}

#[test]
fn identity_at_scale_one_reproduces_source() {
    // 8×8 带噪图案：scale=1 且 anchor 与 hot 相差整数时，必须逐像素恒等还原（无模糊）
    let pixels = source(8, 8, |x, y| {
        let a = (x * 31 + y * 17) as u8;
        let f = |k: u16| (u16::from(a) * k / 255) as u8;
        [f(60), f(120), f(200), a]
    });
    let src = view(&pixels, 8, 8);
    let hot = (2, 1);
    let anchor = (5, 4); // 与 hot 的偏移 (3, 3) 是整数
    let (dw, dh) = (16, 14);
    let mut dst = vec![0u8; (dw * dh * 4) as usize];
    resample_over(&src, hot, anchor, 1.0, &mut dst, (dw, dh));
    for y in 0..8 {
        for x in 0..8 {
            let dx = (x + anchor.0 - hot.0) as usize;
            let d = ((y + anchor.1 - hot.1) as usize * dw as usize + dx) * 4;
            let s = (y as usize * 8 + x as usize) * 4;
            assert_eq!(&dst[d..d + 4], &pixels[s..s + 4], "({x},{y}) 未恒等还原");
        }
    }
    // 恒等映射不该在圆外留下任何像素
    assert_eq!(alpha_at(&dst, dw, 0, 0), 0);
    assert_eq!(alpha_at(&dst, dw, 0, 1), 0);
}

#[test]
fn hotspot_lands_on_anchor_at_any_scale() {
    // 源图只有热点处一个不透明像素：重采样后的 alpha 质心必须精确落在「热点映射到锚点」处
    let hot = (5, 3);
    let pixels = source(16, 16, |x, y| {
        if (x, y) == hot {
            [255, 255, 255, 255]
        } else {
            [0; 4]
        }
    });
    let src = view(&pixels, 16, 16);
    for scale in [1.0f32, 1.5, 2.4, 3.33, 5.0, 1.045] {
        let anchor = (24, 30);
        let (dw, dh) = (120, 120);
        let mut dst = vec![0u8; (dw * dh * 4) as usize];
        resample_over(&src, hot, anchor, scale, &mut dst, (dw, dh));
        let (mut sum_a, mut sum_x, mut sum_y) = (0.0f64, 0.0f64, 0.0f64);
        for y in 0..dh {
            for x in 0..dw {
                let a = alpha_at(&dst, dw, x, y) as f64;
                sum_a += a;
                sum_x += a * (x as f64 + 0.5);
                sum_y += a * (y as f64 + 0.5);
            }
        }
        assert!(sum_a > 0.0, "scale={scale} 采样为空");
        let want_x = anchor.0 as f64 + 0.5 * scale as f64;
        let want_y = anchor.1 as f64 + 0.5 * scale as f64;
        assert!(
            (sum_x / sum_a - want_x).abs() < 0.05,
            "scale={scale} 热点 x 偏移"
        );
        assert!(
            (sum_y / sum_a - want_y).abs() < 0.05,
            "scale={scale} 热点 y 偏移"
        );
    }
}

#[test]
fn diagonal_edge_is_antialiased_without_hard_jump() {
    // 斜边（半平面）：放大 3 倍后斜边必须出现中间灰阶，相邻像素无 255→0 的硬跳变
    let pixels = source(
        24,
        24,
        |x, y| {
            if x <= y {
                [255, 255, 255, 255]
            } else {
                [0; 4]
            }
        },
    );
    let src = view(&pixels, 24, 24);
    let (dw, dh) = (100, 100);
    let mut dst = vec![0u8; (dw * dh * 4) as usize];
    resample_over(&src, (0, 0), (8, 8), 3.0, &mut dst, (dw, dh));
    let mut gray_levels = 0;
    for row in 10..90 {
        let mut prev = 255i32;
        for col in 8..92 {
            let a = alpha_at(&dst, dw, col, row) as i32;
            if (16..=240).contains(&a) {
                gray_levels += 1;
            }
            assert!(
                a <= prev + 1,
                "行 {row} 列 {col} 处出现回升（{prev} → {a}），斜边有锯齿"
            );
            assert!(prev - a < 200, "行 {row} 列 {col} 处硬跳变 {prev} → {a}");
            prev = a;
        }
    }
    assert!(
        gray_levels >= 40,
        "斜边缺少中间灰阶（只有 {gray_levels} 个）"
    );
}

#[test]
fn upscale_preserves_alpha_energy() {
    // 双三次插值对常量场无偏：整块不透明源图放大后总 alpha ≈ scale² × 源总 alpha
    let pixels = source(8, 8, |_, _| [200, 100, 50, 255]);
    let src = view(&pixels, 8, 8);
    let scale = 2.4f32;
    let (dw, dh) = (60, 60);
    let mut dst = vec![0u8; (dw * dh * 4) as usize];
    resample_over(&src, (4, 4), (30, 30), scale, &mut dst, (dw, dh));
    let total: f64 = dst.chunks_exact(4).map(|p| f64::from(p[3])).sum();
    let src_total = 64.0 * 255.0 * f64::from(scale) * f64::from(scale);
    assert!(
        (total - src_total).abs() / src_total < 0.06,
        "总 alpha 偏差过大：{total} vs {src_total}"
    );
}

#[test]
fn premultiplied_alpha_stays_legal() {
    // 带半透明颜色的源图：任意倍率下结果必须满足 RGB ≤ A，且不能溢出
    let pixels = source(10, 10, |x, y| {
        let a = ((x * 37 + y * 53) % 256) as u8;
        let s = |k: u32| (u32::from(a) * k / 255) as u8;
        [s(200), s(90), s(255), a]
    });
    let src = view(&pixels, 10, 10);
    for scale in [0.75f32, 1.0, 1.7, 2.4, 5.0] {
        for prefill in [0u8, 120u8] {
            let (dw, dh) = (90, 90);
            let mut dst = vec![prefill; (dw * dh * 4) as usize];
            resample_over(&src, (3, 6), (40, 20), scale, &mut dst, (dw, dh));
            for px in dst.chunks_exact(4) {
                assert!(
                    px[0].max(px[1]).max(px[2]) <= px[3],
                    "scale={scale} 预乘非法：{px:?}"
                );
            }
        }
    }
}

#[test]
fn outside_source_stays_transparent_and_halo_survives() {
    // 源图外（含窗口边角）保持全透明；全透明源图不破坏已画好的底层（光晕）
    let pixels = source(4, 4, |_, _| [255, 255, 255, 255]);
    let src = view(&pixels, 4, 4);
    let (dw, dh) = (80, 80);
    let mut dst = vec![0u8; (dw * dh * 4) as usize];
    resample_over(&src, (2, 2), (40, 40), 2.0, &mut dst, (dw, dh));
    for &(x, y) in &[(0, 0), (79, 0), (0, 79), (79, 79), (5, 40), (75, 40)] {
        assert_eq!(alpha_at(&dst, dw, x, y), 0, "({x},{y}) 不该被源图污染");
    }
    assert_eq!(alpha_at(&dst, dw, 40, 40), 255, "锚点处应为不透明");
    let empty = source(4, 4, |_, _| [0; 4]);
    let blank = view(&empty, 4, 4);
    let mut base = vec![120u8; (dw * dh * 4) as usize];
    let before = base.clone();
    resample_over(&blank, (2, 2), (40, 40), 3.0, &mut base, (dw, dh));
    assert_eq!(base, before, "全透明源图不该改动底层像素");
}

#[test]
fn invalid_arguments_are_ignored() {
    let pixels = source(4, 4, |_, _| [255, 255, 255, 255]);
    let src = view(&pixels, 4, 4);
    let (dw, dh) = (32, 32);
    let untouched = vec![7u8; (dw * dh * 4) as usize];
    let mut dst = untouched.clone();
    resample_over(&src, (0, 0), (16, 16), 0.0, &mut dst, (dw, dh));
    resample_over(&src, (0, 0), (16, 16), -2.0, &mut dst, (dw, dh));
    resample_over(&src, (0, 0), (16, 16), 2.0, &mut dst, (8, 8));
    let zero = view(&[], 0, 0);
    resample_over(&zero, (0, 0), (16, 16), 2.0, &mut dst, (dw, dh));
    assert_eq!(dst, untouched, "非法参数不该写坏画布");
}
