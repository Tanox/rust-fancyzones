//! 运行时语言状态：`AtomicU8` 承载当前语言，可被托盘/面板随时替换并立即生效。

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use super::detect;
use super::lang::Lang;
use super::pref;

/// 未初始化的哨兵值（`Lang::as_u8` 最大为 9）。
const UNSET: u8 = 0xFF;

static CURRENT: AtomicU8 = AtomicU8::new(UNSET);
/// 只记住首次探测结果，避免重复读盘/查系统语言；不再是唯一真相。
static INIT: OnceLock<Lang> = OnceLock::new();

/// 当前生效语言；热路径只有一次原子读。
pub fn lang() -> Lang {
    let raw = CURRENT.load(Ordering::Relaxed);
    if raw != UNSET {
        return Lang::from_u8(raw);
    }
    init_and_get()
}

/// 并发安全地完成首次探测；`compare_exchange` 保证不覆盖其他线程已设置的值。
fn init_and_get() -> Lang {
    let detected = *INIT.get_or_init(detect::detect);
    let _ = CURRENT.compare_exchange(UNSET, detected.as_u8(), Ordering::AcqRel, Ordering::Relaxed);
    Lang::from_u8(CURRENT.load(Ordering::Acquire))
}

/// 立即切换运行时语言（对同一进程内的 `t`/`tf`/`lookup` 立刻生效）。
pub fn set(lang: Lang) {
    CURRENT.store(lang.as_u8(), Ordering::Release);
}

/// 用户的界面语言选择：跟随系统或某个具体语言。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    System,
    Lang(Lang),
}

impl Choice {
    /// 具体语言；`System` 返回 `None`（由探测链决定）。
    pub const fn lang(self) -> Option<Lang> {
        match self {
            Self::System => None,
            Self::Lang(lang) => Some(lang),
        }
    }

    /// 下拉/菜单中的下标：0 = 跟随系统，1.. 与 `Lang::ALL` 下标对齐。
    pub const fn combo_index(self) -> usize {
        match self {
            Self::System => 0,
            Self::Lang(lang) => lang.as_u8() as usize + 1,
        }
    }

    /// 由下标还原选择；越界回退跟随系统。
    pub fn from_combo_index(index: usize) -> Self {
        if index == 0 {
            return Self::System;
        }
        let slot = index - 1;
        if slot < Lang::ALL.len() {
            Self::Lang(Lang::ALL[slot])
        } else {
            Self::System
        }
    }
}

/// UI 应显示/勾选的选择：env 存在时永远显示 env 语言，否则读偏好（无文件即跟随系统）。
pub fn choice() -> Choice {
    if let Some(lang) = detect::env_lang() {
        return Choice::Lang(lang);
    }
    pref::load()
}

/// 托盘/面板点选的唯一入口：写偏好（失败不阻断）→ 立即切换 → 返回实际生效语言。
pub fn apply(choice: Choice) -> Lang {
    let _ = pref::write(choice);
    let effective =
        detect::env_lang().unwrap_or_else(|| choice.lang().unwrap_or_else(detect::system_lang));
    set(effective);
    effective
}
