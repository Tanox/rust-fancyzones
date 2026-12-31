//! `find_mouse_paint` 的纯逻辑单测：整体不透明度衰减（含预乘合法性与边界钳制）。

use super::*;

#[test]
fn opacity_is_noop_when_fully_opaque_or_above_one() {
    let src: Vec<u8> = (0..32u8).collect();
    let mut px = src.clone();
    apply_opacity(&mut px, 1.0);
    apply_opacity(&mut px, 1.5);
    assert_eq!(px, src, "不透明度 ≥ 1 时不该改动任何像素");
}

#[test]
fn opacity_scales_all_four_channels_proportionally() {
    // 预乘像素：四通道同乘系数，颜色不偏移
    let mut px = vec![100, 60, 20, 200];
    apply_opacity(&mut px, 0.5);
    let k = (0.5f32 * 255.0).round() as u32;
    for (i, c) in [100u32, 60, 20, 200].iter().enumerate() {
        assert_eq!(px[i], (*c * k / 255) as u8);
    }
    // 完全不透明淡到 0：全通道归零（预乘下即完全透明黑）
    let mut zero = vec![100, 60, 20, 200];
    apply_opacity(&mut zero, 0.0);
    assert_eq!(zero, vec![0, 0, 0, 0]);
}

#[test]
fn opacity_preserves_premultiplied_legality() {
    // 预乘像素输入必须本身合法（RGB ≤ A）：满饱和不透明红、饱和半透色与低 alpha 各一
    let mut px = vec![255, 0, 0, 255, 200, 128, 40, 200, 17, 5, 0, 17, 0, 0, 0, 0];
    apply_opacity(&mut px, 0.37);
    for p in px.as_chunks::<4>().0 {
        assert!(p[0].max(p[1]).max(p[2]) <= p[3], "预乘非法：{p:?}");
    }
    // 全通道同乘同一系数（含截断取整）不会把 RGB ≤ A 变成 RGB > A
    assert_eq!(px[0], 94);
    assert_eq!(px[3], 94);
    // 非 4 字节倍数的残余字节不参与缩放（按块遍历）
    let mut odd = vec![10u8, 20, 30, 40, 99];
    apply_opacity(&mut odd, 0.5);
    assert_eq!(odd[4], 99);
}

#[test]
fn opacity_clamps_out_of_range_values() {
    let mut px = vec![200, 200, 200, 200];
    apply_opacity(&mut px, -0.5);
    assert_eq!(px, vec![0, 0, 0, 0]);
    let mut px2 = vec![200, 200, 200, 200];
    apply_opacity(&mut px2, 99.0);
    assert_eq!(px2, vec![200, 200, 200, 200]);
}
