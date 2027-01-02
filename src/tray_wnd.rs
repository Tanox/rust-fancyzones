//! 托盘隐藏窗口消息过程：图标事件、定时器、更新结果与任务栏重建。

use std::sync::atomic::{AtomicU8, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform as p;
use crate::{i18n, ui};

use super::{
    Tray, TASKBAR_CREATED, TIMER_AUTO_UPDATE, TIMER_OPEN_SETTINGS, TIMER_UPDATE_DEFER, WM_TRAY,
};

const DEFER_CHECKED: u8 = 1;
const DEFER_APPLIED: u8 = 2;
/// 模态期间被延后的更新结果消息位掩码（避免 `CHECK_RESULT` / `APPLY_OUTCOME` 永久滞留）。
static DEFERRED_UPDATES: AtomicU8 = AtomicU8::new(0);

/// 更新结果消息对应的延后位；非更新结果消息返回 0。
fn update_defer_bit(msg: u32) -> u8 {
    if msg == crate::update_ui::WM_UPDATE_CHECKED {
        DEFER_CHECKED
    } else if msg == crate::update_ui::WM_UPDATE_APPLIED {
        DEFER_APPLIED
    } else {
        0
    }
}

pub use crate::wm_app_ids::tray::{WM_ELEVATION_WARNING, WM_OPEN_SETTINGS};

/// 向运行中的托盘隐藏窗口投递“打开设置面板”请求；未找到运行实例返回 false。
pub fn request_open_settings() -> bool {
    unsafe {
        // SAFETY: 类名宽串是本帧局部量、活到调用返回；只做查找不接管句柄。
        let class = p::wide("rust-fancyzones-host");
        match FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) {
            Ok(hwnd) if !hwnd.0.is_null() => {
                PostMessageW(Some(hwnd), WM_OPEN_SETTINGS, WPARAM(0), LPARAM(0)).is_ok()
            }
            _ => false,
        }
    }
}

/// 托盘消息循环：模态对话框消息优先分派，循环结束后销毁窗口触发 `WM_DESTROY` 清理。
/// # Safety: 只能在创建托盘宿主窗口的线程调用；消息循环期间 `hwnd` 必须保持有效。
pub(super) unsafe fn pump_messages(hwnd: HWND) {
    let mut msg = MSG::default();
    loop {
        let ret = GetMessageW(&mut msg, None, 0, 0).0;
        if ret == 0 {
            break;
        }
        if ret == -1 {
            break;
        }
        if !ui::dispatch_dialog_message(&mut msg) {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let _ = DestroyWindow(hwnd);
}

/// # Safety: 由系统按窗口类注册的 `lpfnWndProc` 调用，`hwnd` 为本线程活窗口。
pub(super) unsafe extern "system" fn tray_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Tray;
    if msg == WM_DESTROY && !ptr.is_null() {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let mut tray = Box::from_raw(ptr);
        tray.cleanup();
        return LRESULT(0);
    }

    // 已有实例收到第二次 `--settings` 启动的打开请求：不依赖 &mut Tray，模态重入期间也可安全处理
    if msg == WM_OPEN_SETTINGS {
        ui::open();
        return LRESULT(0);
    }

    // 更新结果消息不得被模态守卫吞掉：模态期间登记延后位并起定时器，模态结束后重投
    // （此处不构造 &mut Tray，避免对话框重入时产生别名 UB）。
    let defer_bit = update_defer_bit(msg);
    if defer_bit != 0 && crate::reentry::modal_active() {
        DEFERRED_UPDATES.fetch_or(defer_bit, Ordering::SeqCst);
        let _ = SetTimer(Some(hwnd), TIMER_UPDATE_DEFER, 150, None);
        return LRESULT(0);
    }
    if msg == WM_TIMER && wparam.0 == TIMER_UPDATE_DEFER {
        let _ = KillTimer(Some(hwnd), TIMER_UPDATE_DEFER);
        let pending = DEFERRED_UPDATES.swap(0, Ordering::SeqCst);
        if pending & DEFER_CHECKED != 0 {
            let _ = PostMessageW(
                Some(hwnd),
                crate::update_ui::WM_UPDATE_CHECKED,
                WPARAM(0),
                LPARAM(0),
            );
        }
        if pending & DEFER_APPLIED != 0 {
            let _ = PostMessageW(
                Some(hwnd),
                crate::update_ui::WM_UPDATE_APPLIED,
                WPARAM(0),
                LPARAM(0),
            );
        }
        return LRESULT(0);
    }

    // 模态弹窗/菜单期间会重入派发消息，不得再构造 &mut Tray
    if crate::reentry::modal_active() || ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let tray = &mut *ptr;

    match msg {
        WM_TRAY => {
            match lparam.0 as u32 {
                // 双击打开设置面板：投递 WM_OPEN_SETTINGS（在构造 &mut Tray 之前处理），
                // 避免在本分支直接调用 ui::open() 造成模态重入时再次借用 &mut Tray。
                WM_LBUTTONDBLCLK => {
                    let _ = PostMessageW(Some(hwnd), WM_OPEN_SETTINGS, WPARAM(0), LPARAM(0));
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => tray.show_menu(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_OPEN_SETTINGS => {
            let _ = KillTimer(Some(hwnd), TIMER_OPEN_SETTINGS);
            ui::open();
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_AUTO_UPDATE => {
            let _ = KillTimer(Some(hwnd), TIMER_AUTO_UPDATE);
            // 上次更新助手留下的失败回执：重启后的托盘只提示一次（成功不回执、不打扰）
            if let Some(reason) = crate::update::apply_result::take_failure() {
                tray.balloon_warning(
                    i18n::t("update_title"),
                    &i18n::tf("update_failed", &[&reason]),
                );
            }
            crate::update_ui::request_check(true);
            LRESULT(0)
        }
        m if m == crate::update_ui::WM_UPDATE_CHECKED => {
            if let crate::update_ui::CheckUiAction::Balloon { title, body } =
                crate::update_ui::handle_checked()
            {
                tray.balloon_info(&title, &body);
            }
            LRESULT(0)
        }
        m if m == crate::update_ui::WM_UPDATE_APPLIED => {
            match crate::update_ui::handle_applied() {
                crate::update_ui::ApplyOutcome::Restart => tray.quit_for_update(),
                crate::update_ui::ApplyOutcome::Cancelled => {}
                crate::update_ui::ApplyOutcome::Failed(err) => {
                    let text = i18n::tf("update_failed", &[&err]);
                    let _guard = crate::reentry::ModalGuard::enter();
                    p::msg(
                        Some(tray.hwnd),
                        &text,
                        i18n::t("update_title"),
                        MB_OK | MB_ICONWARNING,
                    );
                }
            }
            LRESULT(0)
        }
        m if m == TASKBAR_CREATED.load(Ordering::SeqCst) && m != 0 => {
            tray.re_add_icon();
            LRESULT(0)
        }
        m if m == WM_ELEVATION_WARNING => {
            tray.balloon_warning(
                i18n::t("elevated_warn_title"),
                i18n::t("elevated_warn_body"),
            );
            LRESULT(0)
        }
        WM_ENDSESSION => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
#[path = "tray_wnd_tests.rs"]
mod tests;
