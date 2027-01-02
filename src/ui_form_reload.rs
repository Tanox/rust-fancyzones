//! 恢复备份后把控件从 `Store` 全量回显，避免后续点「保存」把旧控件值写回覆盖恢复结果。

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform::set_text;
use crate::shortcut;
use crate::store::Store;
use crate::w32;

use super::combo;
use super::hotkey::hotkey_state;
use super::swatch::swatch_set;
use super::toggle::keys::toggle_default;
use super::widgets::parse_color;
use super::Form;

impl Form {
    /// 重新加载磁盘配置并同步所有开关、热键、颜色、整数、下拉、滑块、排除列表与备份历史。
    pub(super) fn reload_from_store(&mut self) {
        self.data.store = Store::load();
        self.data.color = self
            .data
            .store
            .get_string("fancyzones_zoneHighlightColor", "#008CFF");
        swatch_set(self.inputs.swatch, parse_color(&self.data.color));

        for (key, hwnd) in &self.collections.toggles {
            set_toggle(*hwnd, self.data.store.get_bool(key, toggle_default(key)));
        }
        set_toggle(self.controls.autostart_box, shortcut::exists());

        for field in &mut self.collections.colors {
            field.color = self
                .data
                .store
                .get_string(field.id, color_default(field.id));
            swatch_set(field.swatch, parse_color(&field.color));
        }
        for field in &self.collections.ints {
            let value = self
                .data
                .store
                .get_int(field.id, field.default)
                .clamp(field.min, field.max);
            set_text(field.edit, &value.to_string());
        }
        for (key, hwnd) in &self.collections.combos {
            let opts = combo::options_for(key).unwrap_or(&[]);
            let default = combo::default_for(key).unwrap_or(0);
            let value = self.data.store.get_int(key, default);
            combo::fill(*hwnd, opts, combo::index_of(opts, value, default));
        }

        let opacity = self
            .data
            .store
            .get_int("fancyzones_highlight_opacity", 50)
            .clamp(0, 100);
        w32::send(self.inputs.track, w32::TBM_SETPOS, 1, opacity as isize);
        self.sync_track_label();

        for (key, hwnd) in &self.collections.hotkeys {
            hotkey_state(*hwnd).hotkey = self.data.store.get_hotkey(key);
            w32::invalidate(*hwnd);
        }
        let excluded = self.data.store.get_string("fancyzones_excluded_apps", "");
        set_text(self.inputs.edit, &excluded.replace('\r', "\r\n"));
        self.refresh_backup_list();
        self.data.dirty = false;
    }
}

/// 与 `ui_toggle::click` 共用 `GWLP_USERDATA` 状态存储，这里只做静默回显。
fn set_toggle(hwnd: HWND, on: bool) {
    if hwnd.0.is_null() {
        return;
    }
    // SAFETY: 只把布尔当整数写进 `GWLP_USERDATA`（与 `ui_toggle::click` 同一约定），
    // 不存指针，后续解引用方也只按整数读。
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, isize::from(on)) };
    w32::invalidate(hwnd);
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
