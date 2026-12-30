//! 编辑器快速切换热键控件（0–9 数字键）：创建、排布、按键录制、回显与读取。
//! 保存时的合法性/占用校验与写盘见 `editor_commands_save.rs`，录入时的即时冲突提示见 `on_hotkey_change`。

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;

use super::{Editor, ID_HOTKEY};

#[path = "editor_hotkey_record.rs"]
mod record;

use record::parse_input;

/// ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP
const EDIT_STYLE: u32 = 0x0000_0080 | 0x0080_0000 | 0x0001_0000;

impl Editor {
    pub(super) fn build_hotkey(&mut self, inst: HINSTANCE) {
        let hwnd = self.hwnd;
        self.hotkey_label = p::child_window(
            hwnd,
            w!("STATIC"),
            i18n::t("editor_quick_hotkey"),
            0,
            0,
            0,
            inst,
        );
        self.hotkey_edit = p::child_window(hwnd, w!("EDIT"), "", EDIT_STYLE, 0, ID_HOTKEY, inst);
        p::set_font(self.hotkey_label, self.font);
        p::set_font(self.hotkey_edit, self.font);
    }

    pub(super) fn layout_hotkey(&self, left: i32, y1: i32, edit_y: i32, edit_h: i32) {
        let (label, edit) = hotkey_rects(self.scale, left, y1, edit_y, edit_h);
        unsafe {
            let _ = SetWindowPos(
                self.hotkey_label,
                None,
                label.0,
                label.1,
                label.2,
                label.3,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                self.hotkey_edit,
                None,
                edit.0,
                edit.1,
                edit.2,
                edit.3,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    /// 回显选中布局的快速热键（未设置时清空输入框），同步录入缓存并屏蔽回显触发的变更通知。
    pub(crate) fn show_hotkey(&mut self, key: Option<i32>) {
        let text = key.map(|k| k.to_string()).unwrap_or_default();
        let wide = p::wide(&text);
        self.hotkey_value = key;
        self.hotkey_syncing = true;
        unsafe {
            let _ = SetWindowTextW(self.hotkey_edit, PCWSTR(wide.as_ptr()));
        }
        self.hotkey_syncing = false;
    }

    /// 录入输入框变更：按 0–9 即时录制（末位数字生效）、空串清除、非法字符还原。
    pub(super) fn on_hotkey_change(&mut self) {
        if self.hotkey_syncing {
            return;
        }
        match parse_input(&self.read_hotkey()) {
            Ok(key) => {
                if key == self.hotkey_value {
                    return;
                }
                self.show_hotkey(key);
                match key {
                    None => self.set_status(i18n::t("editor_hotkey_none")),
                    Some(k) => {
                        let taken = self
                            .selected
                            .and_then(|i| self.layouts.get(i))
                            .map(|layout| {
                                crate::layout_hotkeys::map().into_iter().any(|(uuid, v)| {
                                    v == k && !uuid.eq_ignore_ascii_case(&layout.uuid)
                                })
                            })
                            .unwrap_or(false);
                        if taken {
                            self.set_status(&i18n::tf("editor_hotkey_taken", &[&k.to_string()]));
                        } else {
                            self.set_status(&i18n::tf("editor_hotkey_recorded", &[&k.to_string()]));
                        }
                    }
                }
            }
            Err(()) => {
                let previous = self.hotkey_value;
                self.show_hotkey(previous);
                self.set_status(i18n::t("editor_invalid_hotkey"));
            }
        }
    }

    /// 读取输入框文本（热键数字或空串）。
    pub(crate) fn read_hotkey(&self) -> String {
        let len = unsafe { GetWindowTextLengthW(self.hotkey_edit) };
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = unsafe { GetWindowTextW(self.hotkey_edit, &mut buf) };
        String::from_utf16_lossy(&buf[..copied.max(0) as usize])
    }
}

/// 解析录入文本：`Ok(Some(k))` 录制数字 `k`、`Ok(None)` 清除、`Err(())` 非法输入。
/// 连续输入数字时取最后按下的数字，符合「按键即录制」语义。
fn parse_input(raw: &str) -> Result<Option<i32>, ()> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(());
    }
    let last = trimmed
        .chars()
        .last()
        .and_then(|c| c.to_digit(10))
        .ok_or(())?;
    Ok(Some(last as i32))
}

/// 控件矩形 `(x, y, width, height)`。
type Rect = (i32, i32, i32, i32);

/// 计算热键标签与输入框矩形：二者同 x 左对齐，宽度分别为 130 / 90 逻辑像素。
/// 标签与输入框位于不同行（y1 与 edit_y），因此宽度不同也不会互相遮挡。
pub(super) fn hotkey_rects(
    scale: f32,
    left: i32,
    y1: i32,
    edit_y: i32,
    edit_h: i32,
) -> (Rect, Rect) {
    let px = |v: f32| (v * scale).round() as i32;
    (
        (left, y1, px(130.0), px(18.0)),
        (left, edit_y, px(90.0), edit_h),
    )
}

#[cfg(test)]
mod tests {
    use super::{hotkey_rects, parse_input};

    #[test]
    fn recorded_input_accepts_digits_and_empty_and_rejects_letters() {
        assert_eq!(parse_input(""), Ok(None));
        assert_eq!(parse_input("   "), Ok(None));
        assert_eq!(parse_input("3"), Ok(Some(3)));
        assert_eq!(parse_input(" 9 "), Ok(Some(9)));
        // 连续按键取最后按下的数字（按键即录制）
        assert_eq!(parse_input("07"), Ok(Some(7)));
        assert_eq!(parse_input("10"), Ok(Some(0)));
        assert_eq!(parse_input("a"), Err(()));
        assert_eq!(parse_input("3a"), Err(()));
        assert_eq!(parse_input("-1"), Err(()));
    }

    #[test]
    fn label_and_edit_share_left_edge_at_any_dpi() {
        // 与 editor_ui_controls.rs::layout 的起始 x 保持一致（逻辑像素）
        let margin = 12.0f32;
        let name_w = 340.0f32;
        let spacing_x = margin + name_w + 16.0;
        let hotkey_left = spacing_x + 102.0;
        let spacing_edit_right = spacing_x + 90.0;
        // WM_GETMINMAXINFO 的最小窗口宽度扣去左右窗口边框
        let min_client_w = 640.0 - 16.0;

        for scale in [1.0f32, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            let px = |v: f32| (v * scale).round() as i32;
            let left = px(hotkey_left);
            let y1 = px(200.0);
            let edit_y = y1 + px(20.0);
            let edit_h = px(24.0);
            let (label, edit) = hotkey_rects(scale, left, y1, edit_y, edit_h);
            assert_eq!(label.0, edit.0, "scale={scale} 标签与输入框应左对齐");
            assert_eq!(label.1, y1);
            assert_eq!(label.2, px(130.0));
            assert_eq!(label.3, px(18.0));
            assert_eq!(edit.1, edit_y);
            assert_eq!(edit.2, px(90.0));
            assert_eq!(edit.3, edit_h);
            assert!(
                px(spacing_edit_right) < left,
                "scale={scale} 不应压住间距输入框"
            );
            assert!(
                left + label.2 <= px(min_client_w),
                "scale={scale} 不应超出最小窗口宽度"
            );
        }
    }
}
