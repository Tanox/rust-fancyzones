//! 窗口判定与移动：可处理判定、DWM 边框修正后的位置设置、吸附与恢复尺寸。
//! 实现拆分为 `window_info`（判定）与 `window_move`（移动与外观）两个子模块。

#[path = "window_info.rs"]
mod info;
#[path = "window_move.rs"]
mod movement;

pub use info::*;
pub use movement::*;
