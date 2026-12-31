//! 动画时间轴与缓动曲线的单测：快速放大不越界、移动续期、静止后缩回、缩回中再放大与 Esc 收尾。

use super::*;

fn close(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}

/// 放大到满倍率后的时间点（放大阶段刚结束）。
const FULL_AT: u64 = GROW_MS;

#[test]
fn easing_curves_hit_endpoints() {
    assert!(close(ease_out_cubic(0.0), 0.0, 1e-6));
    assert!(close(ease_out_cubic(1.0), 1.0, 1e-6));
    assert!(close(ease_in_out(0.0), 0.0, 1e-6));
    assert!(close(ease_in_out(1.0), 1.0, 1e-6));
    // 中点：三次缓出已过 0.8，smoothstep 正好 0.5
    assert!(ease_out_cubic(0.5) > 0.8);
    assert!(close(ease_in_out(0.5), 0.5, 1e-6));
}

#[test]
fn grows_to_target_without_overshoot() {
    let mut tl = Timeline::new(0);
    let first = tl.tick(0);
    // macOS 的放大是「一晃就大」：起步就满不透明度、从原尺寸开始、没有淡入
    assert!(close(first.scale, MIN_SCALE, 1e-3) && close(first.alpha, 1.0, 1e-4));
    let mut peak = 0.0f32;
    for t in (0..GROW_MS).step_by(5) {
        let f = tl.tick(t);
        assert!(close(f.alpha, 1.0, 1e-4), "全程不透明");
        peak = peak.max(f.scale);
    }
    assert!(peak <= MAX_SCALE + 1e-4, "不应回弹越过目标倍率: {peak}");
    assert!(peak <= RENDER_SCALE, "不得超过绘制预留倍率");
    let full = tl.tick(FULL_AT);
    assert!(close(full.scale, MAX_SCALE, 1e-4) && !full.done);
}

#[test]
fn stays_full_while_moving_then_shrinks_after_idle() {
    let timing = Timing::DEFAULT;
    let mut tl = Timeline::configured(0, MAX_SCALE, timing);
    // 指针持续移动：每次触达都把缩回时间往后推，倍率一直保持
    let mut now = FULL_AT;
    for _ in 0..6 {
        let cur = tl.tick(now);
        assert!(close(cur.scale, MAX_SCALE, 1e-4));
        now += timing.idle_ms - 10;
        tl.touch(now, cur);
    }
    let still = tl.tick(now + timing.idle_ms - 1);
    assert!(close(still.scale, MAX_SCALE, 1e-4), "静止未到期应保持放大");
    // 先跨过静止判定那一帧（缩回从该帧起算），再取缩回中途
    let _ = tl.tick(now + timing.idle_ms);
    let shrinking = tl.tick(now + timing.idle_ms + timing.shrink_ms / 2);
    assert!(shrinking.scale < MAX_SCALE && shrinking.scale > MIN_SCALE);
    assert!(close(shrinking.alpha, 1.0, 1e-4), "缩回不改透明度");
    let end = tl.tick(now + timing.idle_ms + timing.shrink_ms);
    assert!(end.done && close(end.scale, MIN_SCALE, 1e-4));
    // 播完后再推进仍是终帧
    assert!(tl.tick(now + 10_000).done);
}

#[test]
fn touch_during_shrink_regrows_from_current_scale() {
    let timing = Timing::DEFAULT;
    let mut tl = Timeline::configured(0, MAX_SCALE, timing);
    // 先到静止判定触发缩回，再取缩回中途的一帧
    let shrink_at = FULL_AT + timing.idle_ms;
    let _ = tl.tick(shrink_at);
    let mid_at = shrink_at + timing.shrink_ms / 2;
    let mid = tl.tick(mid_at);
    assert!(mid.scale > MIN_SCALE && mid.scale < MAX_SCALE && !mid.done);
    tl.touch(mid_at, mid);
    let next = tl.tick(mid_at);
    assert!(
        close(next.scale, mid.scale, 1e-3),
        "重新放大首帧应接续，不回跳"
    );
    let full = tl.tick(mid_at + GROW_MS + 5);
    assert!(close(full.scale, MAX_SCALE, 1e-3), "重新放大后回到目标倍率");
}

#[test]
fn finish_shrinks_from_current_scale() {
    let mut tl = Timeline::new(0);
    let full = tl.tick(FULL_AT + 20);
    tl.finish(FULL_AT + 20, full);
    let mid = tl.tick(FULL_AT + 20 + SHRINK_MS / 2);
    assert!(mid.scale < MAX_SCALE && mid.scale > MIN_SCALE && !mid.done);
    assert!(close(mid.alpha, 1.0, 1e-4));
    let end = tl.tick(FULL_AT + 20 + SHRINK_MS);
    assert!(end.done);
    // 已在缩回中再调 finish 不改变节奏
    tl.finish(FULL_AT + 500, full);
    assert!(tl.tick(FULL_AT + 20 + SHRINK_MS).done);
}

#[test]
fn frames_stay_within_bounds() {
    let timing = Timing::DEFAULT;
    let mut tl = Timeline::configured(0, MAX_SCALE, timing);
    for t in (0..=FULL_AT + timing.idle_ms + timing.shrink_ms + 100).step_by(4) {
        let f = tl.tick(t);
        assert!(
            f.scale >= MIN_SCALE - 1e-4 && f.scale <= RENDER_SCALE,
            "倍率越界 {f:?}"
        );
        assert!((0.0..=1.0).contains(&f.alpha), "透明度越界 {f:?}");
    }
}

#[test]
fn configured_timeline_honours_zoom_and_idle() {
    // 1.5 倍 / 静止 800ms：倍率取设置值，缩回时刻随设置推迟
    let timing = Timing::from_idle(800);
    let mut tl = Timeline::configured(0, 1.5, timing);
    let full = tl.tick(GROW_MS + 5);
    assert!(close(full.scale, 1.5, 1e-3));
    assert!(!tl.tick(GROW_MS + 799).done, "静止未到期不应开始缩回");
    let late = tl.tick(GROW_MS + 800 + SHRINK_MS / 2);
    assert!(late.scale < 1.5 && late.scale > MIN_SCALE);
    // 更大倍率的绘制预留同步放大，峰值仍落在窗口内
    assert!(5.0 <= render_scale(5.0));
    assert_eq!(Timing::from_idle(0).idle_ms, 100);
}
