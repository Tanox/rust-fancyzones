//! 放大动画的节奏与预留倍率（纯逻辑）：放大/缩回时长固定对齐 macOS，
//! 只把「静止多久后缩回」留给设置（`find_my_mouse_duration`）。

/// 动画节奏（毫秒）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Timing {
    /// 放大阶段时长（固定：macOS 是「一晃就大」）。
    pub grow_ms: u64,
    /// 缩回阶段时长（固定：停止晃动后平滑缩回）。
    pub shrink_ms: u64,
    /// 静止判定：指针停止移动多久后开始缩回（唯一可调项）。
    pub idle_ms: u64,
}

impl Timing {
    /// 默认节奏（与 `anim` 的三个默认常量一致）。
    pub(crate) const DEFAULT: Timing = Timing {
        grow_ms: super::anim::GROW_MS,
        shrink_ms: super::anim::SHRINK_MS,
        idle_ms: super::anim::IDLE_MS,
    };

    /// 只改静止判定；钳到 100–800ms，避免手改配置出现「一停就缩」或「久等不缩」。
    pub(crate) fn from_idle(idle_ms: u64) -> Timing {
        Timing {
            grow_ms: super::anim::GROW_MS,
            shrink_ms: super::anim::SHRINK_MS,
            idle_ms: idle_ms.clamp(100, 800),
        }
    }

    /// 整段可见时长下限（放大 + 最短保持 + 缩回），供探针与测试断言。
    #[cfg(test)]
    pub(crate) fn min_visible_ms(&self, idle_ms: u64) -> u64 {
        self.grow_ms + idle_ms + self.shrink_ms
    }
}

/// 绘制预留倍率：按目标倍率留 5% 重采样余量（窗口与画布按它预留）。
pub(crate) const fn render_scale(max_scale: f32) -> f32 {
    max_scale * 1.05
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_timing_matches_macos_like_handfeel() {
        assert_eq!(Timing::DEFAULT.grow_ms, 120);
        assert_eq!(Timing::DEFAULT.shrink_ms, 260);
        assert_eq!(Timing::DEFAULT.idle_ms, 250);
        assert_eq!(Timing::from_idle(250), Timing::DEFAULT);
    }

    #[test]
    fn only_idle_follows_setting_and_clamps_extremes() {
        let slow = Timing::from_idle(800);
        assert_eq!(slow.idle_ms, 800);
        assert_eq!(slow.grow_ms, Timing::DEFAULT.grow_ms);
        assert_eq!(slow.shrink_ms, Timing::DEFAULT.shrink_ms);
        // 过小/过大都钳到 100–800ms，放大与缩回时长不受影响
        assert_eq!(Timing::from_idle(1).idle_ms, 100);
        assert_eq!(Timing::from_idle(99_999).idle_ms, 800);
        assert!(Timing::from_idle(0).min_visible_ms(100) > 0);
        // 预留倍率恒大于目标倍率（重采样不越界）
        assert!(render_scale(3.0) > 3.0);
    }
}
