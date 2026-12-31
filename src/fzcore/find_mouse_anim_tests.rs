//! 动画时间轴与缓动曲线的单测：放大峰值、停留、淡出、重触发接续与 Esc 提前收尾。

use super::*;

/// 整段动画时长（三阶段之和）。
const TOTAL_MS: u64 = GROW_MS + HOLD_MS + FADE_MS;

fn close(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}

#[test]
fn easing_curves_hit_endpoints() {
    assert!(close(ease_out_cubic(0.0), 0.0, 1e-6));
    assert!(close(ease_out_cubic(1.0), 1.0, 1e-6));
    assert!(close(ease_in_out(0.0), 0.0, 1e-6));
    assert!(close(ease_in_out(1.0), 1.0, 1e-6));
    assert!(close(ease_out_back(0.0, OVERSHOOT), 0.0, 1e-6));
    assert!(close(ease_out_back(1.0, OVERSHOOT), 1.0, 1e-6));
    // 中点：三次缓出已过 0.5，smoothstep 正好 0.5
    assert!(ease_out_cubic(0.5) > 0.8);
    assert!(close(ease_in_out(0.5), 0.5, 1e-6));
    // 回弹峰值落在预留余量内
    let peak = (0..=100)
        .map(|i| ease_out_back(i as f32 / 100.0, OVERSHOOT))
        .fold(0.0f32, f32::max);
    assert!(
        peak > 1.02 && peak <= RENDER_SCALE / MAX_SCALE,
        "峰值 {peak}"
    );
}

#[test]
fn grow_overshoots_then_settles_at_max() {
    let mut tl = Timeline::new(0);
    let first = tl.tick(0);
    assert!(close(first.scale, MIN_SCALE, 1e-3));
    assert!(first.alpha < 0.01 && !first.done);
    let mut peak = 0.0f32;
    let mut last_alpha = 0.0f32;
    for t in (5..GROW_MS).step_by(5) {
        let f = tl.tick(t);
        peak = peak.max(f.scale);
        assert!(f.alpha >= last_alpha - 1e-4, "放大阶段透明度应单调不降");
        last_alpha = f.alpha;
    }
    // 2.4 倍的 2% 以上、且不超过绘制预留倍率（回弹「轻微」但不被裁掉）
    assert!(peak > MAX_SCALE * 1.02, "应有轻微回弹: {peak}");
    assert!(peak <= RENDER_SCALE, "回弹超过预留余量: {peak}");
    // 进入停留阶段后回落到目标倍率
    let hold = tl.tick(GROW_MS + 10);
    assert!(close(hold.scale, MAX_SCALE, 1e-4));
    assert!(close(hold.alpha, 1.0, 1e-4));
    assert!(!hold.done);
}

#[test]
fn holds_then_fades_out_and_finishes() {
    let mut tl = Timeline::new(0);
    let hold = tl.tick(GROW_MS + HOLD_MS - 10);
    assert_eq!(hold.scale, MAX_SCALE);
    assert_eq!(hold.alpha, 1.0);
    let fade = tl.tick(GROW_MS + HOLD_MS);
    assert!(fade.alpha > 0.99 && !fade.done);
    let mut prev = 1.0f32;
    for t in (GROW_MS + HOLD_MS..TOTAL_MS).step_by(10) {
        let f = tl.tick(t);
        assert!(f.alpha <= prev + 1e-4, "淡出阶段透明度应单调不增");
        assert!(close(f.scale, MAX_SCALE, 1e-4), "淡出期间倍率保持不变");
        prev = f.alpha;
    }
    let end = tl.tick(TOTAL_MS);
    assert!(end.done);
    assert!(end.alpha < 1e-4);
    // 超过总时长后依然是终帧
    assert!(tl.tick(TOTAL_MS + 500).done);
}

#[test]
fn frames_stay_within_render_bounds() {
    let mut tl = Timeline::new(0);
    for t in (0..=TOTAL_MS + 100).step_by(4) {
        let f = tl.tick(t);
        assert!(
            f.scale >= MIN_SCALE - 1e-4 && f.scale <= RENDER_SCALE,
            "倍率越界 {f:?}"
        );
        assert!((0.0..=1.0).contains(&f.alpha), "透明度越界 {f:?}");
    }
}

#[test]
fn restart_continues_from_current_frame() {
    let mut tl = Timeline::new(0);
    let cur = tl.tick(TOTAL_MS - FADE_MS / 2); // 淡出中途（透明度已明显下降）
    assert!(cur.alpha > 0.0 && cur.alpha < 1.0 && !cur.done);
    tl.restart(2_000, cur);
    let next = tl.tick(2_000);
    assert!(close(next.scale, cur.scale, 1e-3), "重触发首帧倍率应接续");
    assert!(close(next.alpha, cur.alpha, 1e-3), "重触发首帧透明度应接续");
    let peak = tl.tick(2_000 + GROW_MS + 10);
    assert!(close(peak.scale, MAX_SCALE, 1e-4));
    assert!(close(peak.alpha, 1.0, 1e-4));
}

#[test]
fn finish_fades_from_current_opacity() {
    let mut tl = Timeline::new(0);
    let hold = tl.tick(GROW_MS + 20);
    tl.finish(GROW_MS + 20, hold);
    let mid = tl.tick(GROW_MS + 20 + FADE_MS / 2);
    assert!(mid.alpha > 0.0 && mid.alpha < 0.9 && !mid.done);
    assert!(close(mid.scale, MAX_SCALE, 1e-4));
    let end = tl.tick(GROW_MS + 20 + FADE_MS);
    assert!(end.done && end.alpha < 1e-4);
    // 已在淡出中再调 finish 不改变节奏
    tl.finish(GROW_MS + 500, hold);
    assert!(tl.tick(GROW_MS + 20 + FADE_MS).done);
}

#[test]
fn total_duration_matches_spec() {
    assert_eq!(TOTAL_MS, 800);
    assert_eq!(GROW_MS, 150);
    assert_eq!(HOLD_MS, 450);
    assert_eq!(FADE_MS, 200);
}

#[test]
fn restart_from_overshoot_peak_does_not_jump() {
    let mut tl = Timeline::new(0);
    let peak = (0..GROW_MS)
        .step_by(2)
        .map(|t| tl.tick(t))
        .max_by(|a, b| a.scale.total_cmp(&b.scale))
        .expect("放大阶段至少有采样帧");
    assert!(peak.scale > MAX_SCALE, "回弹峰值应高于目标倍率");
    assert!(peak.scale <= RENDER_SCALE, "峰值应在绘制预留内");
    tl.restart(GROW_MS, peak);
    let first = tl.tick(GROW_MS);
    assert!(
        close(first.scale, peak.scale, 1e-4),
        "重触发首帧不应回跳：peak={}，first={}",
        peak.scale,
        first.scale
    );
    let mut max = 0.0f32;
    for t in (GROW_MS..GROW_MS + GROW_MS + HOLD_MS).step_by(4) {
        max = max.max(tl.tick(t).scale);
    }
    assert!(max <= RENDER_SCALE, "重触发后仍不得越过绘制预留");
}

#[test]
fn configured_timeline_honours_zoom_and_duration() {
    // 1.8 倍 / 总时长 400ms：停留阶段倍率取设置值，整段按拆分后的总时长结束
    let timing = Timing::from_total(400);
    let mut tl = Timeline::configured(0, 1.8, timing);
    let hold = tl.tick(timing.grow_ms + 5);
    assert!(close(hold.scale, 1.8, 1e-3) && close(hold.alpha, 1.0, 1e-3));
    assert!(!tl.tick(timing.total_ms() - 1).done);
    assert!(tl.tick(timing.total_ms()).done);
    // 更大倍率的绘制预留同步放大，回弹峰值仍落在窗口内
    let render = render_scale(5.0);
    let peak = (0..=100)
        .map(|i| ease_out_back(i as f32 / 100.0, OVERSHOOT))
        .fold(0.0f32, f32::max);
    assert!(5.0 * peak <= render, "峰值越过预留 {render}");
}
