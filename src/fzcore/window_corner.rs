//! 吸附后按设置取消圆角，解除吸附时还原窗口原有的圆角偏好。
//! Windows 11 起窗口圆角由 DWM 的「窗口角偏好」属性控制：`DWMWCP_DONOTROUND` 取消圆角，
//! 窗口原值由 `DwmGetWindowAttribute` 读出后保存，还原时写回
//! （对齐上游 `WindowUtils::DisableRoundCorners` / `ResetRoundCornersPreference`）。
//! 早于 Windows 11 的系统不识别该属性，调用失败即静默忽略（不影响吸附）。

use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
    DWMWCP_DONOTROUND,
};

static SAVED: OnceLock<Mutex<HashMap<isize, i32>>> = OnceLock::new();

fn saved() -> &'static Mutex<HashMap<isize, i32>> {
    SAVED.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 读窗口当前的圆角偏好；老系统不支持或读取失败时返回 `None`。
fn current(hwnd: HWND) -> Option<i32> {
    let mut value = 0i32;
    let size = size_of::<i32>() as u32;
    // SAFETY: 出参缓冲是本栈帧的 `i32`，`size` 按 `size_of::<i32>()` 给出；老系统不支持该属性时
    // 返回失败，`value` 保持初值 0。
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &mut value as *mut i32 as *mut c_void,
            size,
        )
        .ok()?;
    }
    Some(value)
}

/// 写圆角偏好；失败（老系统不支持）时静默忽略。
fn write(hwnd: HWND, value: i32) {
    let ptr = &value as *const i32 as *const c_void;
    let size = size_of::<i32>() as u32;
    // SAFETY: `ptr` 指向本栈帧的 `value`，`size` 与它一致；DWM 调用期间该局部量一直存活。
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ptr, size);
    }
}

/// 按设置写圆角偏好：`true` 首次保存窗口原值后取消圆角（重复调用幂等）；
/// `false` 等价 `restore`（没有保存值时不动窗口属性）。
pub fn apply(hwnd: HWND, disable: bool) {
    if !disable {
        restore(hwnd);
        return;
    }
    let key = hwnd.0 as isize;
    let mut map = saved().lock().unwrap_or_else(|e| e.into_inner());
    if map.contains_key(&key) {
        return;
    }
    map.insert(key, current(hwnd).unwrap_or(DWMWCP_DEFAULT.0));
    write(hwnd, DWMWCP_DONOTROUND.0);
}

/// 还原窗口原有的圆角偏好并移除保存值；没有保存值时不动窗口属性。
pub fn restore(hwnd: HWND) {
    let previous = saved()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&(hwnd.0 as isize));
    if let Some(value) = previous {
        write(hwnd, value);
    }
}

/// 窗口销毁时丢弃保存的圆角偏好（句柄会被系统复用，留着会污染新窗口）。
pub fn forget(hwnd_raw: isize) {
    saved()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&hwnd_raw);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_preference_values_match_dwm_constants() {
        // DWMWCP_DONOTROUND = 1，DWMWCP_DEFAULT = 0
        assert_eq!(DWMWCP_DONOTROUND.0, 1);
        assert_eq!(DWMWCP_DEFAULT.0, 0);
    }

    #[test]
    fn restore_without_saved_value_leaves_window_untouched() {
        let raw = 0x7ffe_2a01_isize;
        let hwnd = HWND(raw as *mut _);
        // 没有保存值时还原不动窗口属性，也不会留下表项
        restore(hwnd);
        assert!(!has_saved(raw));
        // 取消圆角：保存原值（假 HWND 读不到时回落系统默认）且重复调用幂等
        apply(hwnd, true);
        apply(hwnd, true);
        assert!(has_saved(raw));
        // 关闭设置等价还原：移除保存值
        apply(hwnd, false);
        assert!(!has_saved(raw));
        forget(raw);
    }

    fn has_saved(raw: isize) -> bool {
        let map = saved().lock().unwrap_or_else(|e| e.into_inner());
        map.contains_key(&raw)
    }
}
