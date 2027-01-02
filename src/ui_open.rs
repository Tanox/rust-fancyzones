//! 设置面板打开入口与对话框键盘消息分发。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::store::Store;
use crate::w32;

use super::classes::register_classes;
use super::scroll::track_proc;
use super::widgets::hinst;
use super::{Form, SETTINGS_HWND, WS_TABSTOP_BIT};

pub fn open() -> bool {
    if let Some(hwnd) = SETTINGS_HWND.get() {
        // SAFETY: `hwnd` 取自模块级 `SETTINGS_HWND`，即已存在的面板窗口；两个调用都只改窗口状态。
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
        return true;
    }

    let inst = hinst();
    register_classes(inst);

    let class_name = p::wide("rust-fancyzones-settings-wnd");
    let title = p::wide(i18n::t("app_title"));
    // SAFETY: 两个宽串 `class_name`/`title` 是本帧局部量、活到调用返回；失败由下面判空处理。
    let hwnd = unsafe {
        match CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            w32::style(0x00CE_0000), // WS_OVERLAPPEDWINDOW 去掉 WS_MAXIMIZEBOX
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            super::metrics::WINDOW_W,
            super::metrics::WINDOW_H,
            None,
            None,
            Some(inst),
            None,
        ) {
            Ok(h) => h,
            Err(_) => return false,
        }
    };

    let dpi = p::dpi_of(hwnd);

    let scroll_name = p::wide("FZScroll");
    // SAFETY: 滚动容器同样用本帧宽串 `scroll_name`，父窗口刚创建仍有效；失败返回 NULL 由下面兜住。
    let scroll = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PCWSTR(scroll_name.as_ptr()),
            PCWSTR::null(),
            // 注意：这里不能加 WS_CLIPCHILDREN。分组框是 BS_GROUPBOX（自身不画内部底色），
            // 控件搬走后那块区域只能靠容器自己补底色；一旦裁剪掉子窗口区域就会留下残影。
            w32::style(w32::WS_CHILD | w32::WS_VISIBLE | w32::WS_VSCROLL | WS_TABSTOP_BIT),
            0,
            0,
            100,
            100,
            Some(hwnd),
            Some(HMENU(std::ptr::dangling_mut::<c_void>())),
            Some(inst),
            None,
        )
        .unwrap_or_default()
    };

    let store = Store::load();
    let color = store.get_string("fancyzones_zoneHighlightColor", "#008CFF");

    let form = Box::new(Form {
        hwnd,
        tip: HWND::default(),
        colors: Vec::new(),
        ints: Vec::new(),
        dpi,
        scale: crate::draw_util::dpi_scale(dpi),
        store,
        // 诊断/截图用：RUST_FANCYZONES_TAB=0..4 可指定初始页（越界回落到常规页）
        pane: {
            let mut pane = super::state::Pane::new(scroll, super::tabs::PAGES.len());
            pane.tab_index = std::env::var("RUST_FANCYZONES_TAB")
                .ok()
                .and_then(|v| v.parse().ok())
                .filter(|i: &usize| *i < super::tabs::PAGES.len())
                .unwrap_or(0);
            pane
        },
        groups: Vec::new(),
        group_defs: Vec::new(),
        placements: Vec::new(),
        dirty: false,
        toggles: Vec::new(),
        combos: Vec::new(),
        edit: HWND::default(),
        track: HWND::default(),
        track_value: HWND::default(),
        swatch: HWND::default(),
        hotkeys: Vec::new(),
        color,
        list: HWND::default(),
        gray: Vec::new(),
        layout_list: Vec::new(),
        monitors: Vec::new(),
        monitor_list: HWND::default(),
        btn_apply: HWND::default(),
        font: p::font(crate::draw_util::FONT_FACE, 9.0, dpi, false),
        mono: p::font(crate::draw_util::MONO_FONT_FACE, 9.0, dpi, false),
        btn_save: HWND::default(),
        btn_close: HWND::default(),
        btn_open: HWND::default(),
        btn_update: HWND::default(),
        autostart_box: HWND::default(),
        backup_list: HWND::default(),
        btn_export_backup: HWND::default(),
        btn_restore_backup: HWND::default(),
        btn_open_backup_dir: HWND::default(),
        backup_infos: Vec::new(),
        labels: Vec::new(),
        lang_combo: HWND::default(),
    });

    // SAFETY: `Box::into_raw` 交出 `Form` 所有权、此后本函数不再释放；该裸指针只被窗口
    // 过程借用，`WM_DESTROY` 里 `Box::from_raw` 回收一次。
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(form) as isize);
    }
    // SAFETY: 紧随上面的交接，槽位里就是刚写进去的裸指针；`hwnd` 有效且尚未销毁。
    let form = unsafe { &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Form) };
    form.build();

    // 子类化滑块拦下滚轮，否则滚动面板时会误改不透明度：
    // 旧窗口过程存进 GWLP_USERDATA，真正的替换写入 GWLP_WNDPROC
    // SAFETY: `form.track` 是本窗口的活滑块；旧过程存进 `GWLP_USERDATA` 由 `track_proc`
    // 还原，`SetWindowLongPtrW` 的返回值即旧值，此处只搬运整数。
    unsafe {
        let old = GetWindowLongPtrW(form.track, GWLP_WNDPROC);
        SetWindowLongPtrW(form.track, GWLP_USERDATA, old);
        SetWindowLongPtrW(
            form.track,
            GWLP_WNDPROC,
            track_proc as *const () as usize as isize,
        );
    }

    SETTINGS_HWND.set(hwnd);

    // SAFETY: `window_rect` 只做纯算术；`hwnd` 是刚建好、尚未销毁的面板窗口。
    unsafe {
        let (x, y, width, height) = super::open_size::window_rect(dpi);
        let _ = SetWindowPos(
            hwnd,
            None,
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );

        form.layout();
        form.pane.scroll_y = 0;
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        // 焦点交给滚动容器，避免第一个复选框抢焦点把页面拽下去
        let _ = SetFocus(Some(form.pane.scroll));
        form.layout();
    }

    true
}

/// 让 Tab / Enter 在面板里按对话框规则走。返回 true 表示消息已被消费。
pub fn dispatch_dialog_message(msg: &mut MSG) -> bool {
    let Some(hwnd) = SETTINGS_HWND.get() else {
        return false;
    };
    // SAFETY: `msg` 是消息循环里取到的活 `MSG`，本调用只读它。
    unsafe { IsDialogMessageW(hwnd, msg).as_bool() }
}
