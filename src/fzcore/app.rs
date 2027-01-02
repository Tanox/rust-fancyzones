//! 本体主流程入口：单实例互斥量、隐藏消息窗口、WinEvent 钩子、键盘钩子、
//! 配置轮询热加载与消息循环（运行时支撑见 `app_runtime`）。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HINSTANCE};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::SetWinEventHook;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::state;
use super::watch::Watcher;
use super::{diag, keyboard};

#[path = "app_runtime.rs"]
pub(crate) mod app_runtime;
use super::win_event_hook;
use app_runtime::log;
use app_runtime::{
    core_wnd_proc, panic_free_hooks, parent_pid, set_main_thread, watch_parent, WindowData,
    TIMER_WATCH,
};
use win_event_hook::win_event_proc;

/// 本体入口；返回进程退出码。
pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a.starts_with("--")) {
        platform::setup_console();
        // 自动化探针：输出 PASS/FAIL 行，有失败项时以非零退出码返回
        if args.iter().any(|a| a == "--probe") {
            return if super::probe::run() == 0 { 0 } else { 1 };
        }
        if diag::run(args) {
            return 0;
        }
    }

    unsafe {
        let mutex_name = platform::wide("Local\\rust-fancyzones-core_InstanceMutex");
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
        let class = platform::wide(crate::role::CORE_WINDOW_CLASS);
        let title = platform::wide("rust-fancyzones-core");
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

        set_main_thread();
        super::win_event_hook::set_host(hwnd);
        super::flash::set_host(hwnd);
        super::rotation_preview::set_host(hwnd);
        super::new_window::set_host(hwnd);
        super::drag::set_host(hwnd);
        super::find_mouse::set_host(hwnd);
        if let Some(pid) = parent_pid(args) {
            watch_parent(pid);
        }

        state::with(|_| {});
        // 按已加载的设置决定是否启用「寻找鼠标指针」的鼠标钩子
        super::find_mouse::reload();
        // 虚拟桌面感知：记录当前桌面并同步按应用分区历史；再按窗口属性恢复已吸附记录
        super::desktop::init();
        super::window_props::hydrate();
        // 配置目录文件事件：配置文件一落盘就触发重载（失败时静默退回 400ms 轮询）
        super::watch::start_events(hwnd);
        // 编辑器参数：本体一起就把显示器/工作区写到 editor-parameters.json（失败不阻塞启动）
        let _ = super::editor::save_parameters();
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
        // 前台窗口变化：跟踪活动显示器与上次聚焦的分区
        let foreground_hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        // 顶层窗口创建：识别新窗口，投递给主窗口按设置处理
        let create_hook = SetWinEventHook(
            EVENT_OBJECT_CREATE,
            EVENT_OBJECT_CREATE,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let keyboard_ok = keyboard::install(hwnd);
        log(&format!(
            "启动 version={} keyboard_hook={} move_hook={}",
            env!("CARGO_PKG_VERSION"),
            keyboard_ok,
            !move_hook.0.is_null()
        ));

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0).0;
            if ret == 0 {
                break;
            }
            if ret == -1 {
                log("消息循环异常退出");
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        drop(Box::from_raw(raw));
        super::win_event_hook::clear_host();
        panic_free_hooks(
            move_hook,
            loc_hook,
            destroy_hook,
            foreground_hook,
            create_hook,
        );
        let _ = &mutex;
        log("退出");
    }
    0
}
