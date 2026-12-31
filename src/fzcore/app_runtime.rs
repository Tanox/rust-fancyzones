//! 本体运行时支撑：日志、WinEvent 钩子分发、隐藏消息窗口与父进程守护。

use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::Accessibility::{UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::fzcore::app_reapply::{reapply_snapped, ReapplyReason};
use crate::fzcore::{drag, keyboard, layout_label, monitor, overlay, watch::Watcher};

pub(super) const TIMER_WATCH: usize = 1;

pub(super) struct WindowData {
    pub(super) watcher: Watcher,
}

static MAIN_THREAD: AtomicU32 = AtomicU32::new(0);

#[path = "app_log.rs"]
mod log;
pub use log::log;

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

/// 扫描配置文件指纹，变化时重载设置与布局并按新分区集合重排已吸附窗口。
fn poll_watcher(data: &mut WindowData) {
    if data.watcher.poll() {
        log("配置已重载");
        reapply_snapped(ReapplyReason::ZoneSetChanged);
        // 设置可能改了「寻找鼠标指针」：按新值装/卸鼠标钩子并收起正在播的动画
        crate::fzcore::find_mouse::reload();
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
        // 按键释放（仅旋转预览激活时投递）：旋转和弦松开即收起预览
        m if m == keyboard::WM_APP_KB_UP => {
            crate::fzcore::rotation_preview::on_key_up(lparam.0 as u32);
            LRESULT(0)
        }
        // 拖拽期间的鼠标钩子事件：副鼠标键/中键切换状态、滚轮切换布局
        m if m == drag::WM_APP_DRAG_MOUSE => {
            drag::on_mouse_message(wparam.0);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_WATCH => {
            poll_watcher(data);
            // 仅开关开启时检测低层鼠标钩子是否被系统静默摘钩（关闭后由 sync(false) 停检）
            if crate::fzcore::state::with(|s| s.settings.find_my_mouse) {
                crate::fzcore::find_mouse::ensure_alive();
            }
            if crate::fzcore::desktop::poll() {
                log("虚拟桌面已切换");
                monitor::invalidate_cache();
            }
            LRESULT(0)
        }
        // 配置目录文件事件：立即走同一套指纹判定（定时轮询保留为兜底）
        m if m == crate::fzcore::watch::WM_APP_CONFIG_CHANGED => {
            poll_watcher(data);
            LRESULT(0)
        }
        // 布局切换后的分区闪现 / 旋转提交 / 指针动画到点：分派到各自计时器处理
        WM_TIMER if crate::fzcore::app_timers::handles(wparam.0) => {
            crate::fzcore::app_timers::run(wparam.0);
            LRESULT(0)
        }
        // 托盘/面板请求写编辑器参数：同步回执（1 成功 / 0 失败）
        m if m == crate::fzcore::messages::WM_APP_EDITOR_PARAMS => {
            crate::fzcore::editor::on_params_request()
        }
        // 新窗口出现：按设置移到活动显示器或回到上次分区
        m if m == crate::fzcore::new_window::WM_APP_NEW_WINDOW => {
            let raw = wparam.0 as isize;
            crate::fzcore::new_window::handle(HWND(raw as *mut std::ffi::c_void));
            LRESULT(0)
        }
        // 晃动鼠标成立：在光标处播放放大指针动画（或从当前帧平滑重启）
        m if m == crate::fzcore::find_mouse::WM_APP_FIND_MOUSE => {
            crate::fzcore::find_mouse::on_shake();
            LRESULT(0)
        }
        // 放大指针动画期间光标移动：按最新坐标/形状即时重呈现覆盖层（钩子合并投递）
        m if m == crate::fzcore::find_mouse::WM_APP_FIND_MOUSE_CURSOR => {
            crate::fzcore::find_mouse::on_cursor_moved();
            LRESULT(0)
        }
        // 分辨率/显示接口变化：覆盖层与命中矩形可能失效，先清理拖拽覆盖层再按新几何重排已吸附窗口
        WM_DISPLAYCHANGE => {
            log("显示配置已变更");
            monitor::invalidate_cache();
            drag::reset();
            // 覆盖层几何已失效：先收起正在播的放大指针动画
            crate::fzcore::find_mouse::stop();
            // 失效显示器/失效句柄的覆盖层窗口一并销毁并移出注册表
            overlay::prune();
            reapply_snapped(ReapplyReason::DisplayChanged);
            // 几何已变：重写编辑器参数，下一次打开编辑器按新几何预览
            let _ = crate::fzcore::editor::save_parameters();
            LRESULT(0)
        }
        // DPI 缩放突变：旧几何的放大指针覆盖层可能残留，先收起动画
        WM_DPICHANGED => {
            crate::fzcore::find_mouse::stop();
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
        crate::fzcore::watch::stop_events();
        drag::reset();
        overlay::destroy_all();
        layout_label::hide();
        crate::fzcore::find_mouse::shutdown();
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
