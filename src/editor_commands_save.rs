//! 布局编辑器「保存」：校验名称 / 间距 / 快速热键后写回 `custom-layouts.json` 与 `layout-hotkeys.json`。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;

use super::data;
use super::ui::Editor;

fn read_text(hwnd: HWND) -> String {
    // SAFETY: `hwnd` 是本编辑器里的编辑框；只读长度，返回 0 表示空文本。
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    // SAFETY: `buf` 按上面量到的长度 +1 分配（含结尾 0），容量足够；返回的复制字符数
    // 已按 `max(0)` 钳到缓冲范围内再切片。
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..copied.max(0) as usize])
}

impl Editor {
    pub(super) fn save(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(layout) = self.layouts.get(index).cloned() else {
            return;
        };
        let name = read_text(self.name_edit).trim().to_string();
        if name.is_empty() {
            self.set_status(i18n::t("editor_name_empty"));
            return;
        }
        let spacing = match read_text(self.spacing_edit).trim().parse::<i32>() {
            Ok(value) if (data::MIN_SPACING..=data::MAX_SPACING).contains(&value) => value,
            _ => {
                self.set_status(i18n::t("editor_invalid_spacing"));
                return;
            }
        };
        let hotkey_text = self.read_hotkey().trim().to_string();
        let hotkey = if hotkey_text.is_empty() {
            None
        } else {
            match hotkey_text.parse::<i32>() {
                Ok(k) if (0..=9).contains(&k) => Some(k),
                _ => {
                    self.set_status(i18n::t("editor_invalid_hotkey"));
                    return;
                }
            }
        };
        if let Some(k) = hotkey {
            let taken = crate::layout_hotkeys::map()
                .into_iter()
                .any(|(uuid, v)| v == k && !uuid.eq_ignore_ascii_case(&layout.uuid));
            if taken {
                self.set_status(&i18n::tf("editor_hotkey_taken", &[&k.to_string()]));
                return;
            }
        }
        if let Err(err) = data::save_edit(&layout.uuid, &name, spacing) {
            self.set_status(&i18n::tf("editor_save_failed", &[&err]));
            return;
        }
        if let Err(err) = crate::layout_hotkeys::set(&layout.uuid, hotkey) {
            self.set_status(&i18n::tf("editor_save_failed", &[&err]));
            return;
        }
        self.reload_layouts(Some(index));
        self.set_status(i18n::t("editor_saved"));
    }
}
