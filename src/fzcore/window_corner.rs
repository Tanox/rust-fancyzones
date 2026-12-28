//! 吸附后按设置取消（或恢复）窗口圆角。
//! Windows 11 起窗口圆角由 DWM 的「窗口角偏好」属性控制：
//! `DWMWCP_DONOTROUND` 取消圆角，`DWMWCP_DEFAULT` 交回系统默认。
//! 早于 Windows 11 的系统不识别该属性，调用失败即静默忽略（不影响吸附）。

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT, DWMWCP_DONOTROUND,
};

/// 圆角偏好取值：`true` 取消圆角，`false` 恢复系统默认。
pub(super) fn corner_preference(disable: bool) -> i32 {
    if disable {
        DWMWCP_DONOTROUND.0
    } else {
        DWMWCP_DEFAULT.0
    }
}

/// 按设置把窗口的圆角偏好写下去；失败（老系统不支持）时静默忽略。
pub fn apply(hwnd: HWND, disable: bool) {
    let value = corner_preference(disable);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &value as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::corner_preference;

    #[test]
    fn preference_follows_setting() {
        // DWMWCP_DONOTROUND = 1，DWMWCP_DEFAULT = 0
        assert_eq!(corner_preference(true), 1);
        assert_eq!(corner_preference(false), 0);
    }
}
