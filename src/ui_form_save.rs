//! 设置面板保存、字体随 DPI 重建与布局列表刷新。

use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::hotkey::Hotkey;
use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::hotkey::hotkey_get;
use super::widgets::{insert_row, window_text};
use super::Form;

impl Form {
    /// 保存面板设置；返回 `false` 表示未落盘（热键冲突或写盘失败），关闭窗口时据此保留窗口。
    pub(super) fn save(&mut self) -> bool {
        // 先做热键冲突预检，通过后才改内存 Store，避免拒绝保存时内存与磁盘分叉
        let hotkeys = &self.collections.hotkeys;
        let captured: Vec<(&'static str, Hotkey)> = hotkeys
            .iter()
            .map(|(key, hwnd)| (*key, hotkey_get(*hwnd)))
            .collect();
        let mut index = 0;
        while index < captured.len() {
            let hotkey = &captured[index].1;
            let duplicated = hotkey.code != 0
                && captured
                    .iter()
                    .skip(index + 1)
                    .any(|(_, other)| other.code != 0 && other == hotkey);
            if duplicated {
                let text = i18n::tf("hotkey_duplicate", &[&hotkey.describe()]);
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    Some(self.hwnd),
                    &text,
                    i18n::t("app_title"),
                    MB_OK | MB_ICONWARNING,
                );
                return false;
            }
            index += 1;
        }
        for (key, hotkey) in &captured {
            let current = self.data.store.get_hotkey(key);
            if let Err(conflict) = crate::hotkey_probe::check_change(&current, hotkey) {
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    Some(self.hwnd),
                    &conflict,
                    i18n::t("app_title"),
                    MB_OK | MB_ICONWARNING,
                );
                return false;
            }
        }

        for (id, hwnd) in &self.collections.toggles {
            self.data.store.set_bool(id, super::toggle::get(*hwnd));
        }
        self.data
            .store
            .set_string("fancyzones_zoneHighlightColor", &self.data.color);
        for field in &self.collections.colors {
            self.data.store.set_string(field.id, &field.color);
        }
        for field in &self.collections.ints {
            let value = window_text(field.edit)
                .trim()
                .parse::<i32>()
                .unwrap_or(field.default)
                .clamp(field.min, field.max);
            self.data.store.set_int(field.id, value);
            // SAFETY: `text` 是本帧 `p::wide` 造的宽串，活到下面调用返回；`SetWindowTextW` 只拷贝内容、不接管指针。
            let text = p::wide(&value.to_string());
            unsafe {
                let _ = SetWindowTextW(field.edit, PCWSTR(text.as_ptr()));
            }
        }

        self.save_combos();

        let pos = w32::send(self.inputs.track, w32::TBM_GETPOS, 0, 0) as i32;
        self.data.store.set_int("fancyzones_highlight_opacity", pos);

        for (key, hotkey) in &captured {
            if hotkey.code != 0 {
                self.data.store.set_hotkey(key, hotkey);
            }
        }

        let joined = window_text(self.inputs.edit)
            .split('\n')
            .map(|line| line.trim_end_matches('\r').trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\r");
        self.data
            .store
            .set_string("fancyzones_excluded_apps", &joined);

        match self.data.store.save() {
            Ok(()) => {
                // 开机自启不写入 settings.json，随保存同步 Startup\rust-fancyzones.lnk
                let auto_ok = self.apply_autostart();
                self.data.dirty = false;
                let _guard = crate::reentry::ModalGuard::enter();
                let (text, icon) = if auto_ok {
                    (i18n::t("save_ok").to_string(), MB_ICONINFORMATION)
                } else {
                    (
                        format!("{}\n\n{}", i18n::t("save_ok"), i18n::t("autostart_failed")),
                        MB_ICONWARNING,
                    )
                };
                p::msg(Some(self.hwnd), &text, i18n::t("app_title"), MB_OK | icon);
                true
            }
            Err(err) => {
                let _guard = crate::reentry::ModalGuard::enter();
                p::msg(
                    Some(self.hwnd),
                    &i18n::tf("save_failed", &[&err.to_string()]),
                    i18n::t("app_title"),
                    MB_OK | MB_ICONERROR,
                );
                false
            }
        }
    }

    pub(super) fn refresh_layout_rows(&mut self) {
        let list = self.inputs.list;
        w32::send(list, w32::LVM_DELETEALLITEMS, 0, 0);
        self.collections.gray.clear();
        if self.collections.layout_list.is_empty() {
            insert_row(list, 0, &[i18n::t("no_custom_layout"), "", ""]);
            self.collections.gray.push(true);
            return;
        }
        for (index, layout) in self.collections.layout_list.iter().enumerate() {
            insert_row(
                list,
                index,
                &[&layout.name, &layout.geometry, &layout.applied_to],
            );
            let gray = layout.applied_count == 0;
            self.collections.gray.push(gray);
        }
    }
}
