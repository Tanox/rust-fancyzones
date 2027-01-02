//! 设置面板控件的原生悬浮提示（`tooltips_class32`）：每个开关挂一条四语言说明。

use std::mem::size_of;

use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Controls::{
    TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETMAXTIPWIDTH, TTTOOLINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::w32;

use super::widgets::hinst;
use super::Form;

/// 设置键 → tooltip 词条键（与 `Form::toggles` 一一对应）。
const TIPS: [(&str, &str); 29] = [
    ("fancyzones_shiftDrag", "tip_shift_drag"),
    ("fancyzones_mouseSwitch", "tip_mouse_switch"),
    (
        "fancyzones_mouseMiddleClickSpanningMultipleZones",
        "tip_mouse_middle_click",
    ),
    (
        "fancyzones_overrideSnapHotkeys",
        "tip_override_snap_hotkeys",
    ),
    (
        "fancyzones_makeDraggedWindowTransparent",
        "tip_drag_transparent",
    ),
    ("fancyzones_allowChildWindowSnap", "tip_child_window_snap"),
    ("fancyzones_allowPopupWindowSnap", "tip_popup_window_snap"),
    (
        "fancyzones_disableRoundCornersOnSnap",
        "tip_disable_round_corners",
    ),
    ("fancyzones_zoneSetChange_moveWindows", "tip_zone_set_move"),
    (
        "fancyzones_displayOrWorkAreaChange_moveWindows",
        "tip_display_change_move",
    ),
    ("fancyzones_appLastZone_moveWindows", "tip_app_last_zone"),
    (
        "fancyzones_openWindowOnActiveMonitor",
        "tip_open_on_active_monitor",
    ),
    ("fancyzones_restoreSize", "tip_restore_size"),
    (
        "fancyzones_moveWindowAcrossMonitors",
        "tip_move_across_monitors",
    ),
    ("fancyzones_span_zones_across_monitors", "tip_span_zones"),
    ("fancyzones_show_on_all_monitors", "tip_show_all_monitors"),
    ("fancyzones_quickLayoutSwitch", "tip_quick_layout_switch"),
    ("fancyzones_flashZonesOnQuickSwitch", "tip_flash_zones"),
    (
        "fancyzones_mouseWheelLayoutSwitch",
        "tip_wheel_layout_switch",
    ),
    ("fancyzones_windowSwitching", "tip_window_switching"),
    ("fancyzones_showZoneNumber", "tip_show_zone_number"),
    ("fancyzones_systemTheme", "tip_system_theme"),
    (
        "fancyzones_moveWindowsBasedOnPosition",
        "tip_move_based_on_position",
    ),
    ("fancyzones_monitorRotation", "tip_monitor_rotation"),
    ("use_cursorpos_editor_startupscreen", "tip_cursorpos_editor"),
    ("fancyzones_layoutNameLabelEnabled", "tip_layout_name_label"),
    ("enable_warnings_elevated_apps", "tip_elevated_warnings"),
    ("find_my_mouse", "tip_find_my_mouse"),
    ("find_my_mouse_glow", "tip_find_my_mouse_glow"),
];

pub(super) fn tip_key(id: &str) -> Option<&'static str> {
    TIPS.iter().find(|(key, _)| *key == id).map(|(_, tip)| *tip)
}

impl Form {
    /// 语言切换后重建全部提示：销毁旧提示控件再按当前语言重挂（词条在创建时取）。
    pub(super) fn rebuild_tooltips(&mut self) {
        if !self.tip.0.is_null() {
            unsafe {
                // SAFETY: `self.tip` 是本结构独占的提示窗口，销毁后立即清空句柄，不二次使用。
                let _ = DestroyWindow(self.tip);
            }
            self.tip = HWND::default();
        }
        self.setup_tooltips();
    }

    /// 面板控件建完后创建提示控件并给每个开关挂上说明。
    pub(super) fn setup_tooltips(&mut self) {
        if self.toggles.is_empty() {
            return;
        }
        let inst = hinst();
        // WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX
        let tip = unsafe {
            // SAFETY: 宽串与父句柄都活到调用返回；失败返回 NULL 由下面判空跳过。
            CreateWindowExW(
                WS_EX_TOPMOST,
                w!("tooltips_class32"),
                PCWSTR::null(),
                w32::style(0x8000_0000 | 0x1 | 0x2),
                0,
                0,
                0,
                0,
                Some(self.hwnd),
                None,
                Some(inst),
                None,
            )
            .unwrap_or_default()
        };
        if tip.0.is_null() {
            return;
        }
        self.tip = tip;
        unsafe {
            // SAFETY: `tip` 刚从 `CreateWindowExW` 取得并已判非空，尺寸是纯数值。
            let _ = SetWindowPos(
                tip,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        // 长说明自动换行，避免单行 tooltip 横跨整个屏幕
        w32::send(tip, TTM_SETMAXTIPWIDTH, 0, self.px(380) as isize);
        for (id, control) in &self.toggles {
            if let Some(key) = tip_key(id) {
                add_tip(tip, self.hwnd, *control, i18n::t(key));
            }
        }
        if !self.autostart_box.0.is_null() {
            add_tip(tip, self.hwnd, self.autostart_box, i18n::t("tip_autostart"));
        }
    }
}

fn add_tip(tip: HWND, owner: HWND, control: HWND, text: &str) {
    let mut buf: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    // TOOLINFO.hwnd 是包含该工具的父窗口（开关都挂在滚动容器下）
    let parent = unsafe { GetParent(control) }.unwrap_or(owner); // SAFETY: 只读查询；无父时退化为 `owner`。
    let tool = TTTOOLINFOW {
        cbSize: size_of::<TTTOOLINFOW>() as u32,
        uFlags: TTF_IDISHWND | TTF_SUBCLASS,
        hwnd: parent,
        uId: control.0 as usize,
        lpszText: PWSTR(buf.as_mut_ptr()),
        ..Default::default()
    };
    unsafe {
        // SAFETY: `tool` 的 `cbSize` 已填好、活到本调用返回；`tip` 是活提示窗口。
        let _ = SendMessageW(
            tip,
            TTM_ADDTOOLW,
            Some(WPARAM(0)),
            Some(LPARAM(&tool as *const _ as isize)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{APPEARANCE, DRAG, LABEL_TOGGLE, MISC_TOGGLES, SWITCH, WINDOW_BEHAVIOR};
    use super::*;
    use crate::i18n::{lookup, Lang};

    #[test]
    fn every_toggle_has_a_translated_tip() {
        let mut ids: Vec<&str> = Vec::new();
        for (id, _) in DRAG
            .iter()
            .chain(WINDOW_BEHAVIOR.iter())
            .chain(SWITCH.iter())
            .chain(APPEARANCE.iter())
        {
            ids.push(id);
        }
        ids.push(LABEL_TOGGLE.0);
        ids.extend(MISC_TOGGLES.iter().map(|(id, _)| *id));
        assert_eq!(ids.len(), TIPS.len());
        for id in ids {
            let key = tip_key(id).unwrap_or_else(|| panic!("缺少 tooltip 映射：{id}"));
            for lang in Lang::ALL {
                assert!(!lookup(lang, key).is_empty(), "{lang:?} 的 {key} 为空");
            }
        }
        assert!(tip_key("unknown_key").is_none());
    }
}
