//! 本体运行时支撑：日志、WinEvent 钩子分发、隐藏消息窗口与父进程守护。

use std::ffi::c_void;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::Accessibility::{UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::store;

use crate::fzcore::window;
use crate::fzcore::{drag, keyboard, layout_label, monitor, overlay, state, watch::Watcher};

pub(super) const TIMER_WATCH: usize = 1;
const MAX_LOG_BYTES: u64 = 1024 * 1024;

pub(super) struct WindowData {
    pub(super) watcher: Watcher,
}

static MAIN_THREAD: AtomicU32 = AtomicU32::new(0);

/// 写一行诊断日志到配置目录 `Logs\FancyZonesCore.log`（失败静默，不影响功能）。
/// 超过 1 MiB 时轮转为 `.old`，避免长期运行无限增长。
pub fn log(message: &str) {
    let dir = store::config_dir().join("Logs");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("FancyZonesCore.log");
    let too_big = std::fs::metadata(&path)
        .map(|m| m.len() >= MAX_LOG_BYTES)
        .unwrap_or(false);
    if too_big {
        let old = dir.join("FancyZonesCore.log.old");
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(&path, &old);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(file, "[{}] {message}", std::process::id());
    }
}

/// 配置变化后按设置重新摆放已吸附窗口、清理已销毁窗口的记录。
pub fn reapply_snapped() {
    use windows::Win32::Foundation::HWND as H;
    let settings = state::with(|s| s.settings.clone());
    let list: Vec<isize> = state::with(|s| s.snapped.keys().copied().collect());
    for raw in list {
        let hwnd = H(raw as *mut c_void);
        let alive = unsafe { IsWindow(Some(hwnd)).as_bool() && IsWindowVisible(hwnd).as_bool() };
        if !alive {
            state::with(|s| s.snapped.remove(&raw));
            continue;
        }
        if !settings.zone_set_change_move_windows {
            continue;
        }
        let assignment = state::with(|s| s.snapped.get(&raw).cloned());
        let Some(assignment) = assignment else {
            continue;
        };
        let Some(monitor) = crate::fzcore::monitor::by_handle(assignment.monitor) else {
            continue;
        };
        let layout =
            state::with(|s| crate::fzcore::applied::find_for_monitor(&s.applied, &monitor));
        let zones = crate::fzcore::zones::zones_for(&monitor, &layout);
        window::snap_to_zones(hwnd, &zones, &assignment.zones);
        // 重新套用布局后同样按设置取消圆角
        crate::fzcore::window_corner::apply(hwnd, settings.disable_round_corners);
    }
}

pub(super) fn parent_pid(args: &[String]) -> Option<u32> {
    if let Some(pos) = args.iter().position(|a| a == "--parent-pid") {
        return args.get(pos + 1).and_then(|v| v.parse::<u32>().ok());
    }
    args.first().and_then(|v| v.parse::<u32>().ok())
}

pub(super) fn watch_parent(pid: u32) {
    let thread = MAIN_THREAD.load(Ordering::SeqCst);
    std::thread::spawn(move || unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(handle, INFINITE);
            let _ = windows::Win32::Foundation::CloseHandle(handle);
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    });
}

pub(super) unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    idobject: i32,
    idchild: i32,
    _thread: u32,
    _time: u32,
) {
    if hwnd.0.is_null() {
        return;
    }
    let raw = hwnd.0 as isize;
    match event {
        EVENT_SYSTEM_MOVESIZESTART => drag::on_movesize_start(raw),
        EVENT_SYSTEM_MOVESIZEEND => drag::on_movesize_end(raw),
        // OBJID_WINDOW = 0：只关心窗口本身（忽略光标/子对象等）
        EVENT_OBJECT_LOCATIONCHANGE if idobject == 0 => drag::on_location_change(raw),
        EVENT_OBJECT_DESTROY if idobject == 0 => drag::on_destroy(raw),
        // 前台窗口变化：跟踪活动显示器与上次聚焦的分区
        EVENT_SYSTEM_FOREGROUND => crate::fzcore::new_window::track_foreground(hwnd),
        // 顶层窗口创建：视为新窗口，交给主窗口按设置处理
        EVENT_OBJECT_CREATE if idobject == 0 && idchild == 0 => {
            crate::fzcore::new_window::post_created(raw);
        }
        _ => {}
    }
}

pub(super) unsafe extern "system" fn core_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowData;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let data = &mut *ptr;
    match msg {
        // 低层键盘钩子只投递消息，重 I/O 与窗口操作在此异步执行
        m if m == keyboard::WM_APP_KB_KEY => {
            keyboard::on_key_message(wparam.0 as u32, lparam.0 as u32);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_WATCH => {
            if data.watcher.poll() {
                log("配置已重载");
                reapply_snapped();
            }
            LRESULT(0)
        }
        // 布局切换后的分区闪现到点：收起覆盖层
        WM_TIMER if wparam.0 == crate::fzcore::flash::TIMER_FLASH => {
            crate::fzcore::flash::on_timer();
            LRESULT(0)
        }
        // 新窗口出现：按设置移到活动显示器或回到上次分区
        m if m == crate::fzcore::new_window::WM_APP_NEW_WINDOW => {
            let raw = wparam.0 as isize;
            crate::fzcore::new_window::handle(HWND(raw as *mut c_void));
            LRESULT(0)
        }
        // 分辨率/显示接口变化：覆盖层与命中矩形可能失效，先清理拖拽覆盖层再按新几何重排已吸附窗口
        WM_DISPLAYCHANGE => {
            log("显示配置已变更");
            monitor::invalidate_cache();
            drag::reset();
            if state::with(|s| s.settings.display_or_work_area_change_move_windows) {
                reapply_snapped();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub(super) fn panic_free_hooks(
    move_hook: HWINEVENTHOOK,
    loc_hook: HWINEVENTHOOK,
    destroy_hook: HWINEVENTHOOK,
    foreground_hook: HWINEVENTHOOK,
    create_hook: HWINEVENTHOOK,
) {
    unsafe {
        keyboard::uninstall();
        drag::reset();
        overlay::destroy_all();
        layout_label::hide();
        for hook in [
            move_hook,
            loc_hook,
            destroy_hook,
            foreground_hook,
            create_hook,
        ] {
            if !hook.0.is_null() {
                let _ = UnhookWinEvent(hook);
            }
        }
    }
}

pub(super) fn set_main_thread() {
    MAIN_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
}
