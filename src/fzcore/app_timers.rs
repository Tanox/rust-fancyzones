//! 主窗口计时器到点的分派：闪现分区、旋转预览提交与放大指针逐帧。
//! 三个分支不依赖 `WindowData`，独立成文件以控制 `app_runtime.rs` 的行数。

use super::find_mouse;
use super::flash;
use super::rotation_preview;

/// 该计时器 id 是否由本模块处理。
pub(super) fn handles(timer: usize) -> bool {
    timer == flash::TIMER_FLASH
        || timer == rotation_preview::TIMER_ROTATE
        || timer == find_mouse::TIMER_FIND_MOUSE
}

/// 按计时器 id 分派到对应处理（调用前应先用 `handles` 判定；未知 id 直接忽略）。
pub(super) fn run(timer: usize) {
    match timer {
        flash::TIMER_FLASH => flash::on_timer(),
        rotation_preview::TIMER_ROTATE => rotation_preview::on_timer(),
        find_mouse::TIMER_FIND_MOUSE => find_mouse::on_timer(),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_only_flash_rotate_and_find_mouse() {
        assert!(handles(flash::TIMER_FLASH));
        assert!(handles(rotation_preview::TIMER_ROTATE));
        assert!(handles(find_mouse::TIMER_FIND_MOUSE));
        // 轮询计时器（`TIMER_WATCH = 1`）与其它未登记 id 不归本模块
        assert!(!handles(1));
        assert!(!handles(0));
        assert!(!handles(flash::TIMER_FLASH + 100));
    }

    #[test]
    fn run_ignores_unknown_timer() {
        // 未登记的 id 不应 panic（直接忽略）
        run(0);
        run(99);
    }
}
