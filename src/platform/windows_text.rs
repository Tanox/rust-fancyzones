//! 窗口文字读取与控件文本设置（同文本跳过，避免无谓重绘与闪烁）。

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowTextLengthW, GetWindowTextW, SetWindowTextW,
};

use super::{from_wide, wide};

/// 窗口当前文字（空句柄或长度为 0 时返回空串）。
pub fn window_text(hwnd: HWND) -> String {
    if hwnd.0.is_null() {
        return String::new();
    }
    // SAFETY: 先取长度再按 len+1 建缓冲，GetWindowTextW 最多写入 len 个字符并补 NUL；hwnd 由调用方持有。
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = GetWindowTextW(hwnd, &mut buf);
        from_wide(&buf[..copied.max(0) as usize])
    }
}

/// 设置控件文字：文本与当前相同就跳过 `SetWindowTextW`，避免无谓重绘与闪烁。
/// 面板原地换文案、恢复后回显、编辑器状态提示共用这一份实现。
pub fn set_text(hwnd: HWND, text: &str) {
    if hwnd.0.is_null() || window_text(hwnd) == text {
        return;
    }
    let text_w = wide(text);
    // SAFETY: text_w 是本栈帧持有的 NUL 结尾宽串，SetWindowTextW 只读它，不接管所有权。
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(text_w.as_ptr()));
    }
}
