//! 配置文件变化的文件系统事件源（`FindFirstChangeNotificationW`）：
//! 后台线程等待配置目录写入事件后向本体主窗口投递消息，配置热加载由 400ms 轮询变为近即时；
//! 轮询仍保留为兜底（目录不存在 / 事件丢失时照常生效）。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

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
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::atomic_hwnd::AtomicHwnd;
use crate::platform;
use crate::store;

pub(crate) use crate::wm_app_ids::core::WM_APP_CONFIG_CHANGED;

/// 分段等待时长（毫秒）：让停止信号在半秒内生效，避免后台线程/句柄随本体退出而泄漏。
const WAIT_SLICE_MS: u32 = 500;

static HOST: AtomicHwnd = AtomicHwnd::new();
static STOP: AtomicBool = AtomicBool::new(false);
/// 监听线程句柄（单实例守卫）：旧线程未结束时重复启动只刷新目标窗口。
static THREAD: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);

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
/// 监听线程内是热路径，传入 `HOST.get_unchecked()` 的结果（不额外做 `IsWindow`）。
fn notify_host(target: Option<HWND>) {
    let Some(hwnd) = target else {
        return;
    };
    // SAFETY: `hwnd` 是监听线程入口存下的主窗口句柄（`HOST` 快照），`PostMessageW` 不接管所有权；
    // 窗口已销毁时返回错误，下面只记日志。
    if let Err(err) =
        unsafe { PostMessageW(Some(hwnd), WM_APP_CONFIG_CHANGED, WPARAM(0), LPARAM(0)) }
    {
        crate::fzcore::app::app_runtime::log(&format!("配置变更消息投递失败：{err}"));
    }
}

/// 启动配置目录事件监听（失败时记录诊断日志并退回 400ms 轮询）。
/// 单实例：已有监听线程在跑时只刷新宿主窗口，不再新起线程（避免多线程共享 `STOP`/`HOST`）。
pub fn start_events(host: HWND) {
    let mut slot = THREAD.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_some_and(|h| !h.is_finished()) {
        HOST.set(host);
        return;
    }
    *slot = None;
    let dir = platform::wide(&store::config_dir().to_string_lossy());
    let filter = FILE_NOTIFY_CHANGE_LAST_WRITE
        | FILE_NOTIFY_CHANGE_FILE_NAME
        | FILE_NOTIFY_CHANGE_SIZE
        | FILE_NOTIFY_CHANGE_CREATION;
    // SAFETY: `dir` 是本栈帧的宽串、`as_ptr()` 活到调用返回；返回的句柄是独立所有权，
    // 由下面线程体里 `CloseHandle` 收尾。
    let Ok(handle) = (unsafe { FindFirstChangeNotificationW(PCWSTR(dir.as_ptr()), false, filter) })
    else {
        crate::fzcore::app::app_runtime::log("配置目录事件监听启动失败，已退回 400ms 轮询");
        return;
    };
    STOP.store(false, Ordering::Release);
    HOST.set(host);
    let raw = handle.0 as isize;
    // SAFETY: `raw` 是刚取得、尚未关闭的变更通知句柄；所有权转给本线程，线程退出前
    // `CloseHandle` 只关这一次，别的线程不得再用这个数值。
    *slot = Some(std::thread::spawn(move || unsafe {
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
                    notify_host(HOST.get_unchecked());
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
    }));
}

/// 通知事件监听线程退出并等待其收尾（最多约 `WAIT_SLICE_MS`），随后清空宿主窗口。
/// 由本体消息循环收尾的 `panic_free_hooks` 调用。
pub fn stop_events() {
    STOP.store(true, Ordering::Release);
    let handle = THREAD.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(handle) = handle {
        let _ = handle.join();
    }
    HOST.clear();
}

#[cfg(test)]
#[path = "watch_event_tests.rs"]
mod tests;
