//! 晃动阈值判定的单测：正例、反例、时间窗过期、按键抑制、阈值边界与冷却。

use super::*;

/// 建好状态机并喂入一次基准采样（首采样只建立基准点，不参与累计）。
fn detector_at(start_ms: u64, x: i32) -> Detector {
    let mut d = Detector::new();
    assert!(!d.on_move(start_ms, x, false, TRAVEL_LOGICAL));
    d
}

#[test]
fn quick_left_right_shake_triggers() {
    let mut d = detector_at(1_000, 500);
    // 右 80 → 左 80（反转 1）→ 右 80（反转 2，累计 240 ≥ 100）
    assert!(!d.on_move(1_030, 580, false, 100));
    assert!(!d.on_move(1_060, 500, false, 100));
    assert!(d.on_move(1_090, 580, false, 100));
}

#[test]
fn straight_motion_never_triggers() {
    let mut d = detector_at(0, 0);
    let mut fired = false;
    for i in 1..60i32 {
        fired |= d.on_move(i as u64 * 20, i * 30, false, 100);
    }
    assert!(!fired, "单向直线移动不应触发");
}

#[test]
fn single_reversal_is_not_enough() {
    let mut d = detector_at(0, 0);
    assert!(!d.on_move(30, 400, false, 100)); // 向右远距离
    assert!(!d.on_move(60, 0, false, 100)); // 仅 1 次反转，累计位移已远超阈值
    assert!(d.on_move(90, 400, false, 100)); // 第 2 次反转才成立
}

#[test]
fn travel_boundary_matches_threshold_exactly() {
    // 0→25→0→25→0：反转 3 次，累计位移正好 100
    let sequence = [(0u64, 0i32), (20, 25), (40, 0), (60, 25), (80, 0)];
    let run = |threshold: i32| -> bool {
        let mut d = Detector::new();
        sequence.iter().fold(false, |fired, &(now, x)| {
            d.on_move(now, x, false, threshold) || fired
        })
    };
    assert!(run(100), "累计位移等于阈值应触发");
    assert!(!run(101), "累计位移差 1 像素不应触发");
}

#[test]
fn window_expiry_drops_earlier_motion() {
    let mut d = detector_at(0, 0);
    assert!(!d.on_move(50, 60, false, 100)); // 向右 60
    assert!(!d.on_move(100, 0, false, 100)); // 反转 1，累计 120（差一次反转）
                                             // 距窗口起点 760ms > 700ms：窗口过期，只把本次采样当作新起点，反转计数被丢弃
    assert!(!d.on_move(760, 60, false, 100));
    assert!(!d.on_move(800, 0, false, 100)); // 新窗里的第一段位移，无反转
    assert!(!d.on_move(840, 60, false, 100)); // 新窗里第 1 次反转
    assert!(d.on_move(880, 0, false, 100)); // 新窗里第 2 次反转才触发
}

#[test]
fn pressed_buttons_suppress_and_clear_state() {
    let mut d = detector_at(0, 0);
    assert!(!d.on_move(30, 60, false, 100)); // 位移 60
                                             // 按住左键拖动时来回：一次都不触发，且清空已有统计
    assert!(!d.on_move(60, 0, true, 100));
    assert!(!d.on_move(90, 60, true, 100));
    assert!(!d.on_move(120, 0, true, 100));
    assert!(!d.on_move(150, 60, true, 100));
    // 松开后需要完整的两次反转（拖动期间的来回不算数）
    assert!(!d.on_move(180, 0, false, 100)); // 无反转，只是新窗里的第一段位移
    assert!(!d.on_move(210, 60, false, 100)); // 反转 1
    assert!(d.on_move(240, 0, false, 100)); // 反转 2 → 成立
}

#[test]
fn cooldown_blocks_retrigger_then_allows_again() {
    let mut d = detector_at(0, 0);
    assert!(!d.on_move(30, 60, false, 100));
    assert!(!d.on_move(60, 0, false, 100));
    assert!(d.on_move(90, 60, false, 100)); // 首次成立，冷却到 590ms
                                            // 冷却期内继续晃动：不触发
    assert!(!d.on_move(150, 0, false, 100));
    assert!(!d.on_move(180, 60, false, 100));
    assert!(!d.on_move(210, 0, false, 100));
    assert!(!d.on_move(240, 60, false, 100));
    // 冷却结束后（≥ 590ms）重新晃动 → 再次触发
    assert!(!d.on_move(600, 0, false, 100));
    assert!(!d.on_move(630, 60, false, 100));
    assert!(d.on_move(660, 0, false, 100));
}

#[test]
fn sub_step_jitter_is_ignored() {
    let mut d = Detector::new();
    let mut fired = false;
    for i in 0..200u64 {
        // 每次只移动 2px（< STEP_MIN），来回抖动永远凑不出有效位移
        let x = if i % 2 == 0 { 0 } else { 2 };
        fired |= d.on_move(i * 20, x, false, 100);
    }
    assert!(!fired, "阈值 3px 以下的抖动不应触发");
}

#[test]
fn vertical_only_motion_is_ignored() {
    let mut d = detector_at(0, 0);
    let mut fired = false;
    for i in 1..40u64 {
        fired |= d.on_move(i * 20, 0, false, 100);
    }
    assert!(!fired, "横向坐标不变（纯纵向移动）不应触发");
}

#[test]
fn threshold_scales_with_dpi() {
    assert_eq!(scaled_threshold(96), 100);
    assert_eq!(scaled_threshold(120), 125);
    assert_eq!(scaled_threshold(144), 150);
    assert_eq!(scaled_threshold(192), 200);
    // 非法/过低 DPI 按 96 兜底
    assert_eq!(scaled_threshold(0), 100);
    assert_eq!(scaled_threshold(48), 100);
}

#[test]
fn zero_threshold_still_requires_two_reversals() {
    let mut d = detector_at(0, 0);
    assert!(!d.on_move(30, 30, false, 0)); // 阈值按 1 处理，但只有 0 次反转
    assert!(!d.on_move(60, 0, false, 0)); // 反转 1
    assert!(d.on_move(90, 30, false, 0)); // 反转 2
}
