//! 恢复备份后把控件从 `Store` 全量回显，避免后续点「保存」把旧控件值写回覆盖恢复结果。

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::shortcut;
use crate::store::Store;
use crate::w32;

use super::combo;
use super::hotkey::hotkey_state;
use super::swatch::swatch_set;
use super::widgets::{parse_color, window_text};
use super::{Form, APPEARANCE, DRAG, LABEL_TOGGLE, MISC_TOGGLES, SWITCH, WINDOW_BEHAVIOR};

impl Form {
    /// 重新加载磁盘配置并同步所有开关、热键、颜色、整数、下拉、滑块、排除列表与备份历史。
    pub(super) fn reload_from_store(&mut self) {
        self.store = Store::load();
        self.color = self
            .store
            .get_string("fancyzones_zoneHighlightColor", "#008CFF");
        swatch_set(self.swatch, parse_color(&self.color));

        for (key, hwnd) in &self.toggles {
            set_toggle(*hwnd, self.store.get_bool(key, toggle_default(key)));
        }
        set_toggle(self.autostart_box, shortcut::exists());

        for field in &mut self.colors {
            field.color = self.store.get_string(field.id, color_default(field.id));
            swatch_set(field.swatch, parse_color(&field.color));
        }
        for field in &self.ints {
            let value = self
                .store
                .get_int(field.id, field.default)
                .clamp(field.min, field.max);
            set_text(field.edit, &value.to_string());
        }
        for (key, hwnd) in &self.combos {
            let opts = combo::options_for(key).unwrap_or(&[]);
            let default = combo::default_for(key);
            let value = self.store.get_int(key, default);
            combo::fill(*hwnd, opts, combo::index_of(opts, value, default));
        }

        let opacity = self
            .store
            .get_int("fancyzones_highlight_opacity", 50)
            .clamp(0, 100);
        w32::send(self.track, w32::TBM_SETPOS, 1, opacity as isize);
        self.sync_track_label();

        for (key, hwnd) in &self.hotkeys {
            hotkey_state(*hwnd).hotkey = self.store.get_hotkey(key);
            w32::invalidate(*hwnd);
        }
        let excluded = self.store.get_string("fancyzones_excluded_apps", "");
        set_text(self.edit, &excluded.replace('\r', "\r\n"));
        self.refresh_backup_list();
        self.dirty = false;
    }
}

/// 与 `ui_toggle::click` 共用 `GWLP_USERDATA` 状态存储，这里只做静默回显。
fn set_toggle(hwnd: HWND, on: bool) {
    if hwnd.0.is_null() {
        return;
    }
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, isize::from(on)) };
    w32::invalidate(hwnd);
}

fn set_text(hwnd: HWND, text: &str) {
    if hwnd.0.is_null() || window_text(hwnd) == text {
        return;
    }
    let wide = p::wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(wide.as_ptr()));
    }
}

fn toggle_default(key: &str) -> bool {
    for group in [
        &DRAG[..],
        &WINDOW_BEHAVIOR[..],
        &SWITCH[..],
        &APPEARANCE[..],
    ] {
        if let Some((_, default)) = group.iter().find(|(id, _)| *id == key) {
            return *default;
        }
    }
    if key == LABEL_TOGGLE.0 {
        return LABEL_TOGGLE.1;
    }
    MISC_TOGGLES
        .iter()
        .find(|(id, _)| *id == key)
        .map(|(_, default)| *default)
        .unwrap_or(false)
}

fn color_default(key: &str) -> &'static str {
    match key {
        "fancyzones_zoneColor" => "#AACDFF",
        "fancyzones_zoneBorderColor" | "fancyzones_layoutNameLabelTextColor" => "#FFFFFF",
        "fancyzones_zoneNumberColor" => "#000000",
        "fancyzones_layoutNameLabelBackgroundColor" => "#262626",
        _ => "#008CFF",
    }
}
