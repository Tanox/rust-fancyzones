//! `find_mouse_scale` 的边缘质量单测：斜边抗锯齿（单调、无硬跳变）与放大后的 alpha 能量守恒。

use super::tests::{alpha_at, source, view};
use super::*;

#[test]
fn diagonal_edge_is_antialiased_without_hard_jump() {
    // 斜边（半平面）：放大 3 倍后斜边必须出现中间灰阶，相邻像素无 255→0 的硬跳变。
    // Catmull-Rom（a = -0.5）带负瓣：核支撑碰到源图边界（源图外按全透明处理）时会过冲/振铃，
    // 所以严格单调只在「核支撑完全落在源图内」的内部区域断言，边界带只要求振铃有界。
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
    // 源图 (0..24) 映射到目的 [8, 80)：支撑半径 2 源像素 = 6 目的像素 → 内部区域 [16, 72)
    let (inner0, inner1) = (16i32, 72i32);
    let mut gray_levels = 0;
    for row in inner0..inner1 {
        let mut prev = 255i32;
        for col in inner0..inner1 {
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
    // 边界带：bicubic 过冲允许存在，但回升必须有界（1 像素尖角处实测最大 77）
    let mut max_rise = 0i32;
    for row in 10..90 {
        let mut prev = -1i32;
        for col in 8..92 {
            let a = alpha_at(&dst, dw, col, row) as i32;
            if prev >= 0 {
                max_rise = max_rise.max(a - prev);
            }
            prev = a;
        }
    }
    assert!(max_rise < 100, "边界带振铃过大：回升 {max_rise}");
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
    let total: f64 = dst.as_chunks::<4>().0.iter().map(|p| f64::from(p[3])).sum();
    let src_total = 64.0 * 255.0 * f64::from(scale) * f64::from(scale);
    assert!(
        (total - src_total).abs() / src_total < 0.06,
        "总 alpha 偏差过大：{total} vs {src_total}"
    );
}
