//! 配置文件变化的文件系统事件源（`FindFirstChangeNotificationW`）：
//! 后台线程等待配置目录写入事件后向本体主窗口投递消息，配置热加载由 400ms 轮询变为近即时；
//! 轮询仍保留为兜底（目录不存在 / 事件丢失时照常生效）。

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    HANDLE, HWND, LPARAM, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT, WPARAM,
};
use windows::Win32::Storage::FileSystem::{
    FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
    FILE_NOTIFY_CHANGE_CREATION, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
    FILE_NOTIFY_CHANGE_SIZE,
};
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::platform;
use crate::store;

/// 主窗口消息：配置目录有文件变化（`wParam` / `lParam` 不使用）。
pub(crate) const WM_APP_CONFIG_CHANGED: u32 = WM_APP + 6;

/// 分段等待时长（毫秒）：让停止信号在半秒内生效，避免后台线程/句柄随本体退出而泄漏。
const WAIT_SLICE_MS: u32 = 500;

static HOST: AtomicIsize = AtomicIsize::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

/// 等待结果的分类，便于单测覆盖成功/超时/失败三条路径。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WaitOutcome {
    Signaled,
    Timeout,
    Failed(u32),
}

fn classify_wait(code: u32) -> WaitOutcome {
    if code == WAIT_OBJECT_0.0 {
        WaitOutcome::Signaled
    } else if code == WAIT_TIMEOUT.0 {
        WaitOutcome::Timeout
    } else {
        WaitOutcome::Failed(code)
    }
}

/// 向主窗口投递配置变更消息；失败时写诊断日志，不中断监听线程。
fn notify_host(target: isize) {
    if target == 0 {
        return;
    }
    let hwnd = HWND(target as *mut std::ffi::c_void);
    if let Err(err) =
        unsafe { PostMessageW(Some(hwnd), WM_APP_CONFIG_CHANGED, WPARAM(0), LPARAM(0)) }
    {
        crate::fzcore::app::app_runtime::log(&format!("配置变更消息投递失败：{err}"));
    }
}

/// 启动配置目录事件监听（失败时记录诊断日志并退回 400ms 轮询）。
pub fn start_events(host: HWND) {
    let dir = platform::wide(&store::config_dir().to_string_lossy());
    let filter = FILE_NOTIFY_CHANGE_LAST_WRITE
        | FILE_NOTIFY_CHANGE_FILE_NAME
        | FILE_NOTIFY_CHANGE_SIZE
        | FILE_NOTIFY_CHANGE_CREATION;
    let Ok(handle) = (unsafe { FindFirstChangeNotificationW(PCWSTR(dir.as_ptr()), false, filter) })
    else {
        crate::fzcore::app::app_runtime::log("配置目录事件监听启动失败，已退回 400ms 轮询");
        return;
    };
    STOP.store(false, Ordering::Release);
    HOST.store(host.0 as isize, Ordering::Release);
    let raw = handle.0 as isize;
    std::thread::spawn(move || unsafe {
        let handle = HANDLE(raw as *mut std::ffi::c_void);
        loop {
            if STOP.load(Ordering::Acquire) {
                break;
            }
            let wait = WaitForSingleObject(handle, WAIT_SLICE_MS);
            // 停止信号优先，避免退出时再投递消息或续订通知
            if STOP.load(Ordering::Acquire) {
                break;
            }
            match classify_wait(wait.0) {
                WaitOutcome::Signaled => {
                    notify_host(HOST.load(Ordering::Acquire));
                    if FindNextChangeNotification(handle).is_err() {
                        crate::fzcore::app::app_runtime::log(
                            "配置目录事件续订失败，已退回 400ms 轮询",
                        );
                        break;
                    }
                }
                WaitOutcome::Timeout => continue,
                WaitOutcome::Failed(code) => {
                    crate::fzcore::app::app_runtime::log(&format!(
                        "配置目录事件等待异常（code={code}，WAIT_FAILED={}），已退回 400ms 轮询",
                        WAIT_FAILED.0
                    ));
                    break;
                }
            }
        }
        // 线程退出前关闭通知句柄（对齐上游 `wil::unique_hfile` 的 RAII 关闭）
        let _ = FindCloseChangeNotification(handle);
        HOST.store(0, Ordering::Release);
    });
}

/// 通知事件监听线程退出；由本体消息循环收尾的 `panic_free_hooks` 调用。
pub fn stop_events() {
    STOP.store(true, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_message_does_not_collide_with_other_host_messages() {
        assert_ne!(
            WM_APP_CONFIG_CHANGED,
            crate::fzcore::keyboard::WM_APP_KB_KEY
        );
        assert_ne!(
            WM_APP_CONFIG_CHANGED,
            crate::fzcore::drag::WM_APP_DRAG_MOUSE
        );
        assert_ne!(
            WM_APP_CONFIG_CHANGED,
            crate::fzcore::new_window::WM_APP_NEW_WINDOW
        );
    }

    #[test]
    fn wait_outcome_classifies_signaled_timeout_and_failure() {
        assert_eq!(classify_wait(WAIT_OBJECT_0.0), WaitOutcome::Signaled);
        assert_eq!(classify_wait(WAIT_TIMEOUT.0), WaitOutcome::Timeout);
        assert_eq!(
            classify_wait(WAIT_FAILED.0),
            WaitOutcome::Failed(WAIT_FAILED.0)
        );
    }

    #[test]
    fn stop_signal_is_idempotent_and_notify_host_ignores_zero() {
        notify_host(0);
        stop_events();
        stop_events();
        assert!(STOP.load(Ordering::Acquire));
        // 恢复初值，避免影响同进程内其它测试启动监听
        STOP.store(false, Ordering::Release);
    }
}
