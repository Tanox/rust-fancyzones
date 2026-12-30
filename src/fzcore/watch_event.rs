//! 配置文件变化的文件系统事件源（`FindFirstChangeNotificationW`）：
//! 后台线程等待配置目录写入事件后向本体主窗口投递消息，配置热加载由 400ms 轮询变为近即时；
//! 轮询仍保留为兜底（目录不存在 / 事件丢失时照常生效）。

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::Storage::FileSystem::{
    FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
    FILE_NOTIFY_CHANGE_CREATION, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
    FILE_NOTIFY_CHANGE_SIZE,
};
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::platform;
use crate::store;

/// 主窗口消息：配置目录有文件变化（`wParam` / `lParam` 不使用）。
pub(crate) const WM_APP_CONFIG_CHANGED: u32 = WM_APP + 6;

static HOST: AtomicIsize = AtomicIsize::new(0);

/// 启动配置目录事件监听（失败时静默退回轮询）。
pub fn start_events(host: HWND) {
    let dir = platform::wide(&store::config_dir().to_string_lossy());
    let filter = FILE_NOTIFY_CHANGE_LAST_WRITE
        | FILE_NOTIFY_CHANGE_FILE_NAME
        | FILE_NOTIFY_CHANGE_SIZE
        | FILE_NOTIFY_CHANGE_CREATION;
    let Ok(handle) = (unsafe { FindFirstChangeNotificationW(PCWSTR(dir.as_ptr()), false, filter) })
    else {
        return;
    };
    HOST.store(host.0 as isize, Ordering::Release);
    let raw = handle.0 as isize;
    std::thread::spawn(move || unsafe {
        let handle = HANDLE(raw as *mut std::ffi::c_void);
        loop {
            if WaitForSingleObject(handle, INFINITE).0 != 0 {
                break;
            }
            let target = HOST.load(Ordering::Acquire);
            if target != 0 {
                let _ = PostMessageW(
                    Some(HWND(target as *mut std::ffi::c_void)),
                    WM_APP_CONFIG_CHANGED,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
            if FindNextChangeNotification(handle).is_err() {
                break;
            }
        }
        // 线程退出前关闭通知句柄（对齐上游 `wil::unique_hfile` 的 RAII 关闭）
        let _ = FindCloseChangeNotification(handle);
    });
}

#[cfg(test)]
mod tests {
    use super::WM_APP_CONFIG_CHANGED;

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
}
