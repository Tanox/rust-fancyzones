//! 寻找鼠标的外观参数：由三个设置值（倍率百分比 / 总时长 / 光晕开关）派生，纯逻辑便于单测。
//! 晃动触发时现读设置，因此配置热加载后下一条晃动消息即按新参数播放。

use super::anim;

/// 一次动画的外观参数。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Params {
    /// 目标放大倍率（1.0 = 不放大）。
    pub max_scale: f32,
    /// 三阶段时长。
    pub timing: anim::Timing,
    /// 是否铺光晕。
    pub glow: bool,
}

/// 由三个设置值派生动画参数：倍率按百分比换算且不低于原尺寸，时长按 3:9:4 拆三阶段。
pub(crate) fn params_from(zoom_pct: i32, duration_ms: i32, glow: bool) -> Params {
    Params {
        max_scale: (zoom_pct as f32 / 100.0).max(1.0),
        timing: anim::Timing::from_total(duration_ms.max(0) as u64),
        glow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_shipped_handfeel() {
        // 默认 240% / 800ms / 光晕开，与内置常量一致
        let p = params_from(240, 800, true);
        assert!((p.max_scale - anim::MAX_SCALE).abs() < 1e-6);
        assert_eq!(p.timing, anim::Timing::DEFAULT);
        assert!(p.glow);
    }

    #[test]
    fn zoom_and_duration_follow_settings() {
        let p = params_from(150, 1600, false);
        assert!((p.max_scale - 1.5).abs() < 1e-6);
        assert_eq!(p.timing.total_ms(), 1600);
        assert!(!p.glow);
        // 非法小值不会把倍率压到原尺寸以下，也不会得到 0 时长阶段
        let tiny = params_from(0, 0, true);
        assert!(tiny.max_scale >= 1.0);
        assert!(tiny.timing.grow_ms >= 1 && tiny.timing.hold_ms >= 1 && tiny.timing.fade_ms >= 1);
    }
}
