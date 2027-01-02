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

#[path = "ui_tooltip_tips.rs"]
mod tips;
pub(crate) use tips::tip_key;
#[cfg(test)]
use tips::TIPS;

impl Form {
    /// 语言切换后重建全部提示：销毁旧提示控件再按当前语言重挂（词条在创建时取）。
    pub(super) fn rebuild_tooltips(&mut self) {
        if !self.controls.tip.0.is_null() {
            unsafe {
                // SAFETY: `self.controls.tip` 是本结构独占的提示窗口，销毁后立即清空句柄，不二次使用。
                let _ = DestroyWindow(self.controls.tip);
            }
            self.controls.tip = HWND::default();
        }
        self.setup_tooltips();
    }

    /// 面板控件建完后创建提示控件并给每个开关挂上说明。
    pub(super) fn setup_tooltips(&mut self) {
        if self.collections.toggles.is_empty() {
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
        self.controls.tip = tip;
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
        for (id, control) in &self.collections.toggles {
            if let Some(key) = tip_key(id) {
                add_tip(tip, self.hwnd, *control, i18n::t(key));
            }
        }
        if !self.controls.autostart_box.0.is_null() {
            add_tip(
                tip,
                self.hwnd,
                self.controls.autostart_box,
                i18n::t("tip_autostart"),
            );
        }
    }
}

fn add_tip(tip: HWND, owner: HWND, control: HWND, text: &str) {
    let mut buf: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let parent = unsafe { GetParent(control) }.unwrap_or(owner); // SAFETY: `TOOLINFO.hwnd` 要的是父窗口（开关挂在滚动容器下），只读查询，无父时退化为 `owner`。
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
        let all = DRAG
            .iter()
            .chain(WINDOW_BEHAVIOR.iter())
            .chain(SWITCH.iter());
        for (id, _) in all.chain(APPEARANCE.iter()) {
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
