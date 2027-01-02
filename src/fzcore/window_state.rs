//! 窗口状态表：吸附前的原始尺寸记录与拖拽半透明样式的保存/还原。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::app::app_runtime::log;
use crate::fzcore::window_corner;

use super::{move_window_to, window_rect};

static RESTORE_SIZES: OnceLock<Mutex<HashMap<isize, RECT>>> = OnceLock::new();

fn restore_map() -> &'static Mutex<HashMap<isize, RECT>> {
    RESTORE_SIZES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 吸附前记录窗口原始位置与尺寸（每窗口只在首次吸附时记录）。
pub fn save_window_size(hwnd: HWND) {
    let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
    map.entry(hwnd.0 as isize)
        .or_insert_with(|| window_rect(hwnd));
}

pub fn has_saved_size(hwnd: HWND) -> bool {
    let map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
    map.contains_key(&(hwnd.0 as isize))
}

/// 按记录恢复窗口尺寸（保持当前位置不变），并清除记录。
pub fn restore_window_size(hwnd: HWND) {
    let saved = {
        let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&(hwnd.0 as isize))
    };
    if let Some(saved) = saved {
        let r = window_rect(hwnd);
        move_window_to(
            hwnd,
            RECT {
                left: r.left,
                top: r.top,
                right: r.left + (saved.right - saved.left),
                bottom: r.top + (saved.bottom - saved.top),
            },
        );
    }
}

/// 按记录恢复窗口原始位置与尺寸（键盘路径 `restoreSize`），并清除记录。
pub fn restore_window_rect(hwnd: HWND) {
    let saved = {
        let mut map = restore_map().lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&(hwnd.0 as isize))
    };
    if let Some(rect) = saved {
        move_window_to(hwnd, rect);
    }
}

/// 拖拽透明化前的窗口分层属性快照（对齐上游 `WindowDrag` 保存 `crKey / alpha / dwFlags`）：
/// `has_attrs` 为假表示窗口原本没有分层属性（或读取失败），还原时只回写扩展样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LayeredSaved {
    pub(super) exstyle: isize,
    pub(super) cr_key: u32,
    pub(super) alpha: u8,
    pub(super) dw_flags: u32,
    pub(super) has_attrs: bool,
}

/// 写窗口扩展样式并检查返回值：失败记日志，不 panic（对齐上游 `Logger::error`）。
///
/// # Safety
///
/// `value` 必须是调用方从 `GWL_EXSTYLE` 读回并有意改写的完整样式值（含原有位），`hwnd` 需存活。
unsafe fn write_exstyle(hwnd: HWND, value: isize, action: &str) {
    SetLastError(NO_ERROR);
    if SetWindowLongPtrW(hwnd, GWL_EXSTYLE, value) == 0 && GetLastError() != NO_ERROR {
        log(&format!("拖拽透明化：{action}扩展样式失败"));
    }
}

/// 拖拽透明：进入吸附模式时保存窗口原有分层属性并置半透明，退出时按快照还原
/// （对齐上游 `WindowDrag::SetWindowTransparency` / `ResetWindowTransparency`）。
pub fn set_drag_transparency(hwnd: HWND, enable: bool) {
    let key = hwnd.0 as isize;
    if enable {
        let mut map = transparency_map().lock().unwrap_or_else(|e| e.into_inner());
        if map.contains_key(&key) {
            return;
        }
        // SAFETY: `GetLayeredWindowAttributes` 的三个出参都是本栈帧的可变标量；窗口原本没有
        // 分层属性时返回失败（`has_attrs=false`）。随后只改扩展样式与透明度，不转移窗口所有权。
        unsafe {
            let exstyle = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let (mut cr_key, mut alpha, mut flags) =
                (COLORREF(0), 0u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
            let has_attrs = GetLayeredWindowAttributes(
                hwnd,
                Some(&mut cr_key),
                Some(&mut alpha),
                Some(&mut flags),
            )
            .is_ok();
            if !has_attrs {
                log("拖拽透明化：读取窗口原有分层属性失败");
            }
            // 先入表再改属性：即使随后的 API 失败，退出时也能按快照清理
            map.insert(
                key,
                LayeredSaved {
                    exstyle,
                    cr_key: cr_key.0,
                    alpha,
                    dw_flags: flags.0,
                    has_attrs,
                },
            );
            write_exstyle(hwnd, exstyle | WS_EX_LAYERED.0 as isize, "设置");
            if let Err(err) = SetLayeredWindowAttributes(hwnd, COLORREF(0), 128, LWA_ALPHA) {
                log(&format!("拖拽透明化：设置半透明失败：{err}"));
            }
        }
    } else {
        let saved = {
            let mut map = transparency_map().lock().unwrap_or_else(|e| e.into_inner());
            map.remove(&key)
        };
        let Some(saved) = saved else {
            return;
        };
        // SAFETY: 快照读自同一窗口的 `enable` 分支；先还原分层属性、再回写扩展样式，
        // 顺序与上游 `ResetWindowTransparency` 一致，窗口可能已销毁时两步都只返回失败。
        unsafe {
            if saved.has_attrs {
                let flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(saved.dw_flags);
                let cr_key = COLORREF(saved.cr_key);
                if let Err(err) = SetLayeredWindowAttributes(hwnd, cr_key, saved.alpha, flags) {
                    log(&format!("拖拽透明化：还原分层属性失败：{err}"));
                }
            }
            write_exstyle(hwnd, saved.exstyle, "还原");
        }
    }
}

static TRANSPARENCY: OnceLock<Mutex<HashMap<isize, LayeredSaved>>> = OnceLock::new();

pub(super) fn transparency_map() -> &'static Mutex<HashMap<isize, LayeredSaved>> {
    TRANSPARENCY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 窗口销毁时清除它的尺寸、透明与圆角记录（句柄可能被系统复用，留着会污染新窗口）。
pub fn forget_window(hwnd_raw: isize) {
    restore_map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&hwnd_raw);
    transparency_map()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&hwnd_raw);
    window_corner::forget(hwnd_raw);
}
