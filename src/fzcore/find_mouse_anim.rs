//! 放大动画的时间轴与缓动曲线（纯逻辑，无 Win32 依赖）：
//! 默认 0.15s 缓出放大（带轻微回弹）→ 0.45s 停留 → 0.2s 平滑淡出，总时长 0.8s；
//! 三阶段时长与目标倍率可由设置（`find_my_mouse_duration` / `find_my_mouse_zoom`）改写。
//! 帧间只由 `GetTickCount64` 的时间戳驱动，掉帧时也会直接落在正确位置。

/// 默认放大阶段时长（毫秒）。
#[cfg(test)]
pub(crate) const GROW_MS: u64 = 150;
/// 默认满倍率停留时长（毫秒）。
#[cfg(test)]
pub(crate) const HOLD_MS: u64 = 450;
/// 默认淡出阶段时长（毫秒）。
#[cfg(test)]
pub(crate) const FADE_MS: u64 = 200;
/// 静止倍率：原始图标尺寸的倍数（即不放大）。
pub(crate) const MIN_SCALE: f32 = 1.0;
/// 默认放大目标倍率：放大到 2.4 倍。
#[cfg(test)]
pub(crate) const MAX_SCALE: f32 = 2.4;
/// 回弹力度：`ease_out_back` 的过冲系数，峰值约为目标的 1.045 倍（轻微「弹一下」）。
pub(crate) const OVERSHOOT: f32 = 1.1;

pub(crate) use super::timing::{render_scale, Timing};

/// 默认目标倍率下的绘制预留倍率（窗口与临时画布按它预留）。
#[cfg(test)]
pub(crate) const RENDER_SCALE: f32 = render_scale(MAX_SCALE);

/// 一帧的渲染参数。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// 相对原始图标尺寸的放大倍率（1.0 = 原尺寸）。
    pub scale: f32,
    /// 整体不透明度（0..=1）。
    pub alpha: f32,
    /// 动画是否已播完（此时应隐藏窗口并停表）。
    pub done: bool,
}

impl Frame {
    /// 终帧：透明度归零，图标回到静止倍率。
    pub(crate) const fn ended() -> Frame {
        Frame {
            scale: MIN_SCALE,
            alpha: 0.0,
            done: true,
        }
    }
}

/// 三次缓出：起步快、收尾稳。
pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// 平滑进退（smoothstep）：两端导数为 0，淡出没有突兀的起止。
pub(crate) fn ease_in_out(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// 缓出回弹：越过 1 后再回落，`overshoot` 越大弹得越明显（0 退化为三次缓出）。
pub(crate) fn ease_out_back(t: f32, overshoot: f32) -> f32 {
    let u = t.clamp(0.0, 1.0) - 1.0;
    1.0 + u * u * ((overshoot + 1.0) * u + overshoot)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Grow,
    Hold,
    Fade,
}

/// 动画时间轴状态机：`tick` 推进并产出当前帧。
#[derive(Clone, Copy, Debug)]
pub(crate) struct Timeline {
    phase: Phase,
    /// 当前阶段开始的时刻（毫秒）。
    phase_start: u64,
    /// 放大阶段的起始倍率 / 淡出阶段的起始透明度（重触发与提前收尾时接续当前画面）。
    from_scale: f32,
    from_alpha: f32,
    /// 目标倍率与绘制预留倍率（跟随设置）。
    max_scale: f32,
    render: f32,
    timing: Timing,
}

impl Timeline {
    /// 从 `now_ms` 开始一段默认动画（从原尺寸淡入放大到 2.4 倍）。
    #[cfg(test)]
    pub(crate) fn new(now_ms: u64) -> Self {
        Self::configured(now_ms, MAX_SCALE, Timing::DEFAULT)
    }

    /// 按设置指定的目标倍率与三阶段时长开始一段动画。
    pub(crate) fn configured(now_ms: u64, max_scale: f32, timing: Timing) -> Self {
        let max_scale = max_scale.max(MIN_SCALE);
        Self {
            phase: Phase::Grow,
            phase_start: now_ms,
            from_scale: MIN_SCALE,
            from_alpha: 0.0,
            max_scale,
            render: render_scale(max_scale),
            timing,
        }
    }

    /// 重新触发：以当前帧的倍率与透明度为起点继续放大，避免画面跳变。
    pub(crate) fn restart(&mut self, now_ms: u64, current: Frame) {
        self.phase = Phase::Grow;
        self.phase_start = now_ms;
        // 回弹峰值可能略高于 max_scale：钳到绘制预留倍率，避免重触发首帧回跳
        self.from_scale = current.scale.clamp(MIN_SCALE, self.render);
        self.from_alpha = current.alpha.clamp(0.0, 1.0);
    }

    /// 提前收尾（Esc）：从当前透明度进入淡出，倍率原地保持。
    pub(crate) fn finish(&mut self, now_ms: u64, current: Frame) {
        if self.phase == Phase::Fade {
            return;
        }
        self.phase = Phase::Fade;
        self.phase_start = now_ms;
        self.from_scale = current.scale.clamp(MIN_SCALE, self.render);
        self.from_alpha = current.alpha.clamp(0.0, 1.0);
    }

    /// 推进到 `now_ms` 并返回这一帧；跨阶段时自动落入下一阶段。
    pub(crate) fn tick(&mut self, now_ms: u64) -> Frame {
        let elapsed = now_ms.saturating_sub(self.phase_start);
        match self.phase {
            Phase::Grow => {
                if elapsed >= self.timing.grow_ms {
                    self.phase = Phase::Hold;
                    self.phase_start += self.timing.grow_ms;
                    self.from_scale = self.max_scale;
                    self.from_alpha = 1.0;
                    return self.tick(now_ms);
                }
                let u = elapsed as f32 / self.timing.grow_ms as f32;
                let eased = ease_out_back(u, OVERSHOOT);
                Frame {
                    scale: self.from_scale + (self.max_scale - self.from_scale) * eased,
                    alpha: self.from_alpha + (1.0 - self.from_alpha) * ease_out_cubic(u),
                    done: false,
                }
            }
            Phase::Hold => {
                if elapsed >= self.timing.hold_ms {
                    self.phase = Phase::Fade;
                    self.phase_start += self.timing.hold_ms;
                    self.from_scale = self.max_scale;
                    self.from_alpha = 1.0;
                    return self.tick(now_ms);
                }
                Frame {
                    scale: self.max_scale,
                    alpha: 1.0,
                    done: false,
                }
            }
            Phase::Fade => {
                if elapsed >= self.timing.fade_ms {
                    return Frame::ended();
                }
                let u = elapsed as f32 / self.timing.fade_ms as f32;
                Frame {
                    scale: self.from_scale,
                    alpha: self.from_alpha * (1.0 - ease_in_out(u)),
                    done: false,
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "find_mouse_anim_tests.rs"]
mod tests;
