//! 放大动画的节奏与预留倍率（纯逻辑）：三阶段时长由总时长按 3:9:4 拆分，目标倍率带 5% 回弹余量。

/// 三阶段时长（毫秒）：由总时长拆分（默认 800ms → 150/450/200）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Timing {
    pub grow_ms: u64,
    pub hold_ms: u64,
    pub fade_ms: u64,
}

impl Timing {
    /// 默认节奏（与 `anim` 的三个默认常量一致）。
    #[cfg(test)]
    pub(crate) const DEFAULT: Timing = Timing {
        grow_ms: super::anim::GROW_MS,
        hold_ms: super::anim::HOLD_MS,
        fade_ms: super::anim::FADE_MS,
    };

    /// 按总时长拆分；各阶段下限 1ms，总时长钳到 200–4000ms，避免手改配置出现空转或超长动画。
    pub(crate) fn from_total(total_ms: u64) -> Timing {
        let total = total_ms.clamp(200, 4000);
        Timing {
            grow_ms: (total * 3 / 16).max(1),
            hold_ms: (total * 9 / 16).max(1),
            fade_ms: (total * 4 / 16).max(1),
        }
    }

    /// 整段时长（毫秒）。
    #[cfg(test)]
    pub(crate) fn total_ms(&self) -> u64 {
        self.grow_ms + self.hold_ms + self.fade_ms
    }
}

/// 绘制预留倍率：按目标倍率留 5% 回弹余量。
pub(crate) const fn render_scale(max_scale: f32) -> f32 {
    max_scale * 1.05
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_split_matches_shipped_handfeel() {
        let t = Timing::from_total(800);
        assert_eq!((t.grow_ms, t.hold_ms, t.fade_ms), (150, 450, 200));
        assert_eq!(t, Timing::DEFAULT);
    }

    #[test]
    fn split_follows_total_and_clamps_extremes() {
        let slow = Timing::from_total(1600);
        assert_eq!((slow.grow_ms, slow.hold_ms, slow.fade_ms), (300, 900, 400));
        assert_eq!(slow.total_ms(), 1600);
        // 过小/过大都钳到 200–4000ms，且每个阶段至少 1ms（不会出现 0 除法）
        let tiny = Timing::from_total(1);
        assert!(tiny.grow_ms >= 1 && tiny.hold_ms >= 1 && tiny.fade_ms >= 1);
        assert_eq!(Timing::from_total(99_999).total_ms(), 4000);
        // 预留倍率恒大于目标倍率（回弹峰值不被裁掉）
        assert!(render_scale(2.4) > 2.4);
    }
}
