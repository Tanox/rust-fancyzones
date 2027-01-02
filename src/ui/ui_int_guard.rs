//! 整数输入框的「失焦即纠正」：空值 / 非整数 / 越界一律按 `[min, max]` 纠正并写回。
//!
//! 上游设置页用 `NumericUpDown`，非法输入根本进不去；本面板是裸 `EDIT`，
//! 原来只在保存时静默 `unwrap_or(default).clamp(..)`，用户看不出被改过。
//! 现在失焦即纠正，保存走同一套解释规则，两处口径不会再分叉。

use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;

use super::widgets::window_text;
use super::Form;

/// 一次解释的结果：`value` 是要落库的值，`issue` 说明原文本哪里不合规（`None` 即本来就合法）。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Fix {
    pub(super) value: i32,
    pub(super) issue: Option<Issue>,
}

/// 不合规的四类：空、非整数、低于下限、高于上限。
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Issue {
    Empty,
    NotNumber,
    Low,
    High,
}

/// 按 `[min, max]` 解释一段输入：空与非数字保留 `current`，越界收到最近的边界。
pub(super) fn interpret(text: &str, min: i32, max: i32, current: i32) -> Fix {
    let text = text.trim();
    if text.is_empty() {
        return Fix {
            value: current,
            issue: Some(Issue::Empty),
        };
    }
    let parsed = match text.parse::<i32>() {
        Ok(value) => value,
        Err(_) => {
            return Fix {
                value: current,
                issue: Some(Issue::NotNumber),
            }
        }
    };
    if parsed < min {
        Fix {
            value: min,
            issue: Some(Issue::Low),
        }
    } else if parsed > max {
        Fix {
            value: max,
            issue: Some(Issue::High),
        }
    } else {
        Fix {
            value: parsed,
            issue: None,
        }
    }
}

impl Form {
    /// 失焦纠正第 `index` 个整数框：不合规就写回合法值并置脏，合规则一个字节都不动。
    pub(super) fn coerce_int_field(&mut self, index: usize) {
        let Some(field) = self.collections.ints.get(index) else {
            return;
        };
        let (edit, default, min, max) = (field.edit, field.default, field.min, field.max);
        let fix = interpret(&window_text(edit), min, max, default);
        if fix.issue.is_none() {
            return;
        }
        self.data.dirty = true;
        // SAFETY: `text` 是本帧 `p::wide` 造的宽串，活到调用返回；`SetWindowTextW` 只拷贝内容、不接管指针。
        let text = p::wide(&fix.value.to_string());
        unsafe {
            let _ = SetWindowTextW(edit, PCWSTR(text.as_ptr()));
        }
    }
}

#[cfg(test)]
#[path = "ui_int_guard_tests.rs"]
mod tests;
