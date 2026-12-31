//! 系统标准光标槽位表与「隐藏光标」相关的纯逻辑（零 Win32 调用，便于单测）：
//! 16 个系统光标按下标排成槽位，隐藏时把每个 id 替换成一枚全透明光标，
//! 其热点 `x = 槽位号、y = 0`——隐藏期间读回当前光标热点即可识别正在用哪一种光标。

/// 被替换的 16 个系统标准光标 id，顺序即槽位号：
/// 箭头、I 形、忙、十字、上箭头、调整大小、图标、斜向三组、横竖、移动、禁止、手形、后台忙、帮助。
/// 其中 `OCR_SIZE`（32640）部分系统不接受 `SetSystemCursor`，安装时逐个尝试、失败即跳过。
pub(crate) const CURSOR_IDS: [u32; 16] = [
    32512, 32513, 32514, 32515, 32516, 32640, 32641, 32642, 32643, 32644, 32645, 32646, 32648,
    32649, 32650, 32651,
];

/// 箭头（`OCR_NORMAL`）槽位：未知或取不到当前形状时的兜底源图。
pub(crate) const ARROW_SLOT: usize = 0;

/// 槽位 → 全透明替身光标的热点（`x` 编码槽位号，`y` 恒 0）。
pub(crate) fn encode_slot(slot: usize) -> (u32, u32) {
    (slot as u32, 0)
}

/// 从当前光标的热点反解槽位：仅当 `y = 0` 且 `x` 在槽位范围内才有效，
/// 否则说明当前光标不是我们的编码替身（例如尚未隐藏或应用私有光标），返回 `None`。
pub(crate) fn decode_slot(hot_x: u32, hot_y: u32) -> Option<usize> {
    (hot_y == 0 && (hot_x as usize) < CURSOR_IDS.len()).then_some(hot_x as usize)
}

/// 是否应隐藏系统光标：必须正在显示且未被系统抑制。
/// 光标本就被隐藏（应用自绘光标）或被抑制（触摸/无指针输入）时不做替换，避免多余的系统调用。
pub(crate) fn should_hide(showing: bool, suppressed: bool) -> bool {
    showing && !suppressed
}

/// 形状切换判定：检测到合法槽位才切换，否则保持当前槽位（取不到时画面不跳变）。
pub(crate) fn resolve_slot(current: usize, detected: Option<usize>, count: usize) -> usize {
    match detected {
        Some(slot) if slot < count => slot,
        _ => current,
    }
}

#[cfg(test)]
#[path = "find_mouse_cursor_ids_tests.rs"]
mod tests;
