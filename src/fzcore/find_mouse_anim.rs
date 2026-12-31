//! 放大动画的时间轴与缓动曲线（纯逻辑，无 Win32 依赖），对齐 macOS「摇动鼠标指针以定位」：
//! 晃动成立后指针在 `GROW_MS` 内快速放大到目标倍率（不淡入、不回弹、全程不透明）；
//! 之后只要指针还在移动就一直保持放大，静止超过 `idle_ms` 再用 `SHRINK_MS` 平滑缩回原尺寸，
//! 缩回与系统光标交接时不改变透明度，因此没有闪一下的中间态。
//! 目标倍率与静止判定由设置（`find_my_mouse_zoom` / `find_my_mouse_duration`）改写。

/// 默认放大阶段时长（毫秒）：macOS 是「一晃就大」，不做慢速淡入。
pub(crate) const GROW_MS: u64 = 120;
/// 默认缩回阶段时长（毫秒）：停止晃动后平滑缩回原尺寸。
pub(crate) const SHRINK_MS: u64 = 260;
/// 默认静止判定（毫秒）：指针停止移动多久后开始缩回。
pub(crate) const IDLE_MS: u64 = 250;
/// 静止倍率：原始图标尺寸的倍数（即不放大）。
pub(crate) const MIN_SCALE: f32 = 1.0;
/// 默认放大目标倍率：约 3 倍（与 macOS 观感一致）。
pub(crate) const MAX_SCALE: f32 = 3.0;

pub(crate) use super::timing::{render_scale, Timing};

/// 默认目标倍率下的绘制预留倍率（窗口与临时画布按它预留，留重采样余量）。
#[cfg(test)]
pub(crate) const RENDER_SCALE: f32 = render_scale(MAX_SCALE);

/// 一帧的渲染参数。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// 相对原始图标尺寸的放大倍率（1.0 = 原尺寸）。
    pub scale: f32,
    /// 整体不透明度（0..=1）：对齐 macOS，放大与缩回全程保持 1.0。
    pub alpha: f32,
    /// 动画是否已播完（此时应隐藏窗口并停表）。
    pub done: bool,
}

impl Frame {
    /// 终帧：缩回原尺寸且不可见。
    pub(crate) const fn ended() -> Frame {
        Frame {
            scale: MIN_SCALE,
            alpha: 0.0,
            done: true,
        }
    }
}

/// 三次缓出：放大起步快、收尾稳（macOS 的放大没有回弹，过冲会显得「抖」）。
pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// 平滑进退（smoothstep）：两端导数为 0，缩回的起止都不突兀。
pub(crate) fn ease_in_out(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Grow,
    Full,
    Shrink,
}

/// 动画时间轴状态机：放大 → 保持（随指针移动续期）→ 缩回，`tick` 推进并产出当前帧。
#[derive(Clone, Copy, Debug)]
pub(crate) struct Timeline {
    phase: Phase,
    /// 当前阶段开始的时刻（毫秒）。
    phase_start: u64,
    /// 本阶段起始倍率（续期与提前收尾时接续当前画面，不跳变）。
    from_scale: f32,
    /// 目标倍率与绘制预留倍率（跟随设置）。
    max_scale: f32,
    render: f32,
    timing: Timing,
    /// 保持阶段的截止时刻：指针每动一次就往后推 `idle_ms`。
    idle_until: u64,
}

impl Timeline {
    /// 从 `now_ms` 开始一段默认动画（原尺寸 → 3 倍）。
    pub(crate) fn new(now_ms: u64) -> Self {
        Self::configured(now_ms, MAX_SCALE, Timing::DEFAULT)
    }

    /// 按设置指定的目标倍率与节奏开始一段动画。
    pub(crate) fn configured(now_ms: u64, max_scale: f32, timing: Timing) -> Self {
        let max_scale = max_scale.max(MIN_SCALE);
        Self {
            phase: Phase::Grow,
            phase_start: now_ms,
            from_scale: MIN_SCALE,
            max_scale,
            render: render_scale(max_scale),
            timing,
            idle_until: now_ms.saturating_add(timing.idle_ms),
        }
    }

    /// 指针移动（晃动或跟随）：保持阶段续期；已经在缩回则从当前倍率重新放大。
    pub(crate) fn touch(&mut self, now_ms: u64, current: Frame) {
        self.idle_until = now_ms.saturating_add(self.timing.idle_ms);
        if self.phase == Phase::Shrink {
            self.phase = Phase::Grow;
            self.phase_start = now_ms;
            self.from_scale = current.scale.clamp(MIN_SCALE, self.render);
        }
    }

    /// 提前收尾（Esc）：从当前倍率直接进入缩回，透明度不变。
    pub(crate) fn finish(&mut self, now_ms: u64, current: Frame) {
        if self.phase == Phase::Shrink {
            return;
        }
        self.phase = Phase::Shrink;
        self.phase_start = now_ms;
        self.from_scale = current.scale.clamp(MIN_SCALE, self.render);
    }

    /// 推进到 `now_ms` 并返回这一帧；跨阶段时自动落入下一阶段。
    pub(crate) fn tick(&mut self, now_ms: u64) -> Frame {
        let elapsed = now_ms.saturating_sub(self.phase_start);
        match self.phase {
            Phase::Grow => {
                if elapsed >= self.timing.grow_ms {
                    self.phase = Phase::Full;
                    self.from_scale = self.max_scale;
                    return self.tick(now_ms);
                }
                let u = elapsed as f32 / self.timing.grow_ms as f32;
                Frame {
                    scale: self.from_scale + (self.max_scale - self.from_scale) * ease_out_cubic(u),
                    alpha: 1.0,
                    done: false,
                }
            }
            Phase::Full => {
                if now_ms >= self.idle_until {
                    self.phase = Phase::Shrink;
                    self.phase_start = now_ms;
                    self.from_scale = self.max_scale;
                    return self.tick(now_ms);
                }
                Frame {
                    scale: self.max_scale,
                    alpha: 1.0,
                    done: false,
                }
            }
            Phase::Shrink => {
                if elapsed >= self.timing.shrink_ms {
                    return Frame::ended();
                }
                let u = elapsed as f32 / self.timing.shrink_ms as f32;
                Frame {
                    scale: self.from_scale + (MIN_SCALE - self.from_scale) * ease_in_out(u),
                    alpha: 1.0,
                    done: false,
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "find_mouse_anim_tests.rs"]
mod tests;
