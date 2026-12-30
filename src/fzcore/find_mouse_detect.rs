//! 晃动鼠标的触发判定（纯逻辑，无 Win32 依赖）：在时间窗内统计「左右方向反转次数」与
//! 「累计水平位移」，两者同时达到阈值才算一次晃动。阈值按 DPI 缩放后由调用方传入，
//! 判定本身与坐标系、DPI、窗口句柄都无关，便于单测。

/// 判定时间窗（毫秒）：两次反转必须落在同一个 700ms 窗内。
pub(crate) const WINDOW_MS: u64 = 700;
/// 时间窗内需要的方向反转次数（右→左→右 即 2 次，对齐「来回晃动」的手感）。
pub(crate) const REVERSALS: usize = 2;
/// 累计位移阈值（逻辑像素 @96DPI；实际阈值按 DPI 缩放，见 `scaled_threshold`）。
pub(crate) const TRAVEL_LOGICAL: i32 = 100;
/// 单次采样位移小于该值视为手抖噪声：不记方向、不记位移，横坐标留待后续累积再判。
pub(crate) const STEP_MIN: i32 = 3;
/// 触发后的冷却（毫秒）：避免同一次连续晃动反复触发；冷却结束后再次晃动即重新触发。
pub(crate) const COOLDOWN_MS: u64 = 500;

/// 逻辑阈值换算为物理像素（四舍五入；DPI 小于 96 一律按 96 处理）。
pub(crate) const fn scaled_threshold(dpi: u32) -> i32 {
    let dpi = if dpi < 96 { 96 } else { dpi } as i32;
    (TRAVEL_LOGICAL * dpi + 48) / 96
}

/// 晃动判定的采样状态机；`on_move` 是唯一入口。
#[derive(Clone, Copy, Debug)]
pub(crate) struct Detector {
    /// 当前统计窗的起点（毫秒）。
    window_start: u64,
    /// 上一次计入统计的横坐标（纵向移动不参与判定）。
    last_x: i32,
    have_last: bool,
    /// 最近一次有效移动方向：1 向右、-1 向左、0 尚未定方向。
    dir: i8,
    travel: i32,
    reversals: usize,
    cooldown_until: u64,
}

impl Detector {
    pub(crate) const fn new() -> Self {
        Self {
            window_start: 0,
            last_x: 0,
            have_last: false,
            dir: 0,
            travel: 0,
            reversals: 0,
            cooldown_until: 0,
        }
    }

    /// 从 `now_ms` 起以 `x` 为基准重开一个统计窗（保留冷却时间）。
    fn restart_window(&mut self, now_ms: u64, x: i32) {
        self.window_start = now_ms;
        self.last_x = x;
        self.have_last = true;
        self.dir = 0;
        self.travel = 0;
        self.reversals = 0;
    }

    /// 喂入一次鼠标移动采样，返回 `true` 表示此刻晃动成立（调用方随即触发动画）。
    ///
    /// - `buttons_down`：左/右/中/X 任一键按下时为真——拖拽窗口、框选期间不触发，
    ///   并把已有统计清空（避免松键瞬间把拖动过程算进晃动）。
    /// - `threshold_px`：累计位移阈值（物理像素，已按 DPI 缩放；小于 1 按 1 处理）。
    pub(crate) fn on_move(
        &mut self,
        now_ms: u64,
        x: i32,
        buttons_down: bool,
        threshold_px: i32,
    ) -> bool {
        if buttons_down {
            self.restart_window(now_ms, x);
            return false;
        }
        // 冷却期内或首个采样：只刷新基准点，不累计
        if now_ms < self.cooldown_until || !self.have_last {
            self.restart_window(now_ms, x);
            return false;
        }
        if now_ms.saturating_sub(self.window_start) > WINDOW_MS {
            // 时间窗过期：本次采样作为新窗起点，此前的位移与反转不再算数
            self.restart_window(now_ms, x);
            return false;
        }
        let dx = x - self.last_x;
        if dx.abs() < STEP_MIN {
            // 微小抖动：不计方向也不推进基准点，等位移累积到 STEP_MIN 再算
            return false;
        }
        self.last_x = x;
        let dir: i8 = if dx > 0 { 1 } else { -1 };
        if self.dir != 0 && dir != self.dir {
            self.reversals += 1;
        }
        self.dir = dir;
        self.travel = self.travel.saturating_add(dx.abs());
        if self.reversals < REVERSALS || self.travel < threshold_px.max(1) {
            return false;
        }
        // 成立：清空统计并进入冷却，避免同一次连续晃动重复触发
        self.restart_window(now_ms, x);
        self.cooldown_until = now_ms.saturating_add(COOLDOWN_MS);
        true
    }
}

#[cfg(test)]
#[path = "find_mouse_detect_tests.rs"]
mod tests;
