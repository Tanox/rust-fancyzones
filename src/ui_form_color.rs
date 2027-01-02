//! 设置面板颜色选择：调用系统颜色对话框并更新对应样例块。

use windows::Win32::Foundation::*;
use windows::Win32::UI::Controls::Dialogs::{ChooseColorW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW};

use super::swatch::swatch_set;
use super::widgets::parse_color;
use super::Form;

impl Form {
    pub(super) fn choose_color(&self, current: &str) -> Option<(String, COLORREF)> {
        let mut custom = [COLORREF(0x00FF_FFFF); 16];
        let mut dialog = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.hwnd,
            rgbResult: parse_color(current),
            lpCustColors: custom.as_mut_ptr(),
            Flags: windows::Win32::UI::Controls::Dialogs::CHOOSECOLOR_FLAGS(
                CC_RGBINIT.0 | CC_FULLOPEN.0,
            ),
            ..Default::default()
        };
        let answer = {
            // 颜色对话框是模态循环：进入前标记重入保护，退出后立即释放
            let _guard = crate::reentry::ModalGuard::enter();
            // SAFETY: `dialog` 是本栈帧构造完整（含 `cbSize`）的 `CHOOSECOLORW`，
            // 模态循环期间该局部量一直存活。
            unsafe { ChooseColorW(&mut dialog) }
        };
        if !answer.as_bool() {
            return None;
        }
        let rgb = dialog.rgbResult.0;
        let r = rgb & 0xFF;
        let g = (rgb >> 8) & 0xFF;
        let b = (rgb >> 16) & 0xFF;
        Some((format!("#{r:02X}{g:02X}{b:02X}"), dialog.rgbResult))
    }

    pub(super) fn pick_color(&mut self) {
        let Some((hex, rgb)) = self.choose_color(&self.data.color.clone()) else {
            return;
        };
        self.data.color = hex;
        swatch_set(self.inputs.swatch, rgb);
        self.data.dirty = true;
    }

    pub(super) fn pick_color_at(&mut self, index: usize) {
        let Some(field) = self.collections.colors.get(index) else {
            return;
        };
        let Some((hex, rgb)) = self.choose_color(&field.color) else {
            return;
        };
        if let Some(field) = self.collections.colors.get_mut(index) {
            field.color = hex;
            swatch_set(field.swatch, rgb);
            self.data.dirty = true;
        }
    }
}
