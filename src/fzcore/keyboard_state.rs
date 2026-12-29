//! 低层键盘钩子的按键状态跟踪：过滤自动重复并维护修饰键按下集合。
//! 只存原子位图，钩子回调内无锁、无堆分配。

use std::sync::atomic::{AtomicU64, Ordering};

const WORDS: usize = 4;

/// 256 个虚拟键的按下状态位图（vk 低 8 位索引）。
static KEYS_DOWN: [AtomicU64; WORDS] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];

fn slot(vk: u32) -> (usize, u64) {
    let vk = vk & 0xFF;
    ((vk as usize) >> 6, 1u64 << (vk & 63))
}

/// 记录一次按键按下；返回 `true` 表示该键已处于按下态（系统自动重复）。
pub(super) fn press(vk: u32) -> bool {
    let (word, mask) = slot(vk);
    KEYS_DOWN[word].fetch_or(mask, Ordering::AcqRel) & mask != 0
}

/// 记录一次按键释放。
pub(super) fn release(vk: u32) {
    let (word, mask) = slot(vk);
    KEYS_DOWN[word].fetch_and(!mask, Ordering::AcqRel);
}

/// 指定虚拟键当前是否处于按下态。
pub(super) fn is_down(vk: u32) -> bool {
    let (word, mask) = slot(vk);
    KEYS_DOWN[word].load(Ordering::Acquire) & mask != 0
}

/// 清空全部按键状态（重新安装钩子时调用）。
pub(super) fn reset() {
    for word in &KEYS_DOWN {
        word.store(0, Ordering::Release);
    }
}

/// 由已跟踪的按键集合计算修饰键位掩码（不依赖 `GetAsyncKeyState` 的时序）。
pub(super) fn modifiers() -> u32 {
    // 通用 VK 与左右专用 VK 都可能出现在低层钩子事件里
    let any = |keys: &[u32]| keys.iter().any(|&vk| is_down(vk));
    let mut bits = 0;
    if any(&[0x5B, 0x5C]) {
        bits |= super::MOD_WIN;
    }
    if any(&[0x11, 0xA2, 0xA3]) {
        bits |= super::MOD_CTRL;
    }
    if any(&[0x12, 0xA4, 0xA5]) {
        bits |= super::MOD_ALT;
    }
    if any(&[0x10, 0xA0, 0xA1]) {
        bits |= super::MOD_SHIFT;
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::super::{MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};
    use super::*;

    #[test]
    fn repeat_detection_and_modifier_tracking() {
        let _guard = super::super::tests::lock();
        reset();
        assert!(!press(0x31));
        assert!(press(0x31));
        release(0x31);
        assert!(!press(0x31));
        reset();

        assert!(!press(0x5B));
        assert!(!press(0xA2));
        assert_eq!(modifiers(), MOD_WIN | MOD_CTRL);
        release(0x5B);
        assert!(!press(0xA4));
        assert_eq!(modifiers(), MOD_CTRL | MOD_ALT);
        release(0xA2);
        release(0xA4);
        assert!(!press(0x10));
        assert_eq!(modifiers(), MOD_SHIFT);
        release(0x10);
        assert_eq!(modifiers(), 0);
        reset();
    }
}
