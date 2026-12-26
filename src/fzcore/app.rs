//! 本体主流程：单实例互斥量、隐藏消息窗口、WinEvent 钩子、键盘钩子、
//! 配置轮询热加载与消息循环。

use std::ffi::c_void;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentThreadId, OpenProcess, WaitForSingleObject, INFINITE,
    PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::{platform, store};

use super::state;
use super::window;
use super::{diag, drag, keyboard, overlay, watch::Watcher};

const TIMER_WATCH: usize = 1;
const MAX_LOG_BYTES: u64 = 1024 * 1024;

struct WindowData {
    watcher: Watcher,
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
        let Some(monitor) = super::monitor::by_handle(assignment.monitor) else {
            continue;
        };
        let layout = state::with(|s| super::applied::find_for_monitor(&s.applied, &monitor));
        let zones = super::zones::zones_for(&monitor, &layout);
        window::snap_to_zones(hwnd, &zones, &assignment.zones);
    }
}

fn parent_pid(args: &[String]) -> Option<u32> {
    if let Some(pos) = args.iter().position(|a| a == "--parent-pid") {
        return args.get(pos + 1).and_then(|v| v.parse::<u32>().ok());
    }
    args.first().and_then(|v| v.parse::<u32>().ok())
}

fn watch_parent(pid: u32) {
    let thread = MAIN_THREAD.load(Ordering::SeqCst);
    std::thread::spawn(move || unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(handle, INFINITE);
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    });
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    idobject: i32,
    _idchild: i32,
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
        _ => {}
    }
}

unsafe extern "system" fn core_wnd_proc(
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
        WM_TIMER if wparam.0 == TIMER_WATCH => {
            if data.watcher.poll() {
                log("配置已重载");
                reapply_snapped();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn panic_free_hooks(
    move_hook: HWINEVENTHOOK,
    loc_hook: HWINEVENTHOOK,
    destroy_hook: HWINEVENTHOOK,
) {
    unsafe {
        keyboard::uninstall();
        drag::reset();
        overlay::destroy_all();
        for hook in [move_hook, loc_hook, destroy_hook] {
            if !hook.0.is_null() {
                let _ = UnhookWinEvent(hook);
            }
        }
    }
}

/// 本体入口；返回进程退出码。
pub fn run(args: &[String]) -> i32 {
    // release 配置 panic=abort，钩子仍会在进程中止前写下最后现场
    std::panic::set_hook(Box::new(|info| {
        log(&format!("panic: {info}"));
    }));
    if args.iter().any(|a| a.starts_with("--")) {
        platform::setup_console();
        if diag::run(args) {
            return 0;
        }
    }

    unsafe {
        let mutex_name = platform::wide("Local\\FancyZonesCore_InstanceMutex");
        let mutex = match CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr())) {
            Ok(handle) => handle,
            Err(_) => return 1,
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return 0;
        }

        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return 1;
        };
        let class = platform::wide("FancyZonesCoreWindow");
        let title = platform::wide("FancyZonesCore");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(core_wnd_proc),
            hInstance: HINSTANCE(module.0),
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return 1;
        }
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(HINSTANCE(module.0)),
            None,
        ) else {
            return 1;
        };

        MAIN_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        if let Some(pid) = parent_pid(args) {
            watch_parent(pid);
        }

        state::with(|_| {});
        let data = Box::new(WindowData {
            watcher: Watcher::new(),
        });
        let raw = Box::into_raw(data);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw as isize);
        let _ = SetTimer(Some(hwnd), TIMER_WATCH, 400, None);

        let move_hook = SetWinEventHook(
            EVENT_SYSTEM_MOVESIZESTART,
            EVENT_SYSTEM_MOVESIZEEND,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let loc_hook = SetWinEventHook(
            EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_OBJECT_LOCATIONCHANGE,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let destroy_hook = SetWinEventHook(
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_DESTROY,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let keyboard_ok = keyboard::install();
        log(&format!(
            "启动 version={} keyboard_hook={} move_hook={}",
            env!("CARGO_PKG_VERSION"),
            keyboard_ok,
            !move_hook.0.is_null()
        ));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        drop(Box::from_raw(raw));
        panic_free_hooks(move_hook, loc_hook, destroy_hook);
        let _ = &mutex;
        log("退出");
    }
    0
}
