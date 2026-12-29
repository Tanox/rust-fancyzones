//! macOS 原生界面入口（AppKit）：NSApplication 菜单栏托盘（NSStatusItem）、
//! 委托动作分发、辅助功能权限检测与设置面板呼出。

use std::ffi::c_void;

use super::ax;
use super::ffi::{Id, Sel};
use super::msg::{
    msg0_id, msg1_f64_id, msg1_id, msg3_id, msg_void0, msg_void1_bool, msg_void1_i64, msg_void1_id,
};
use super::objc::{add_method, allocate_class, cls, nsstring, register_class, selector};
use super::panel::{refresh_from_store, set_status};
use super::snap;
use super::state::lock_state;
use super::window::build_settings_window;

/// NSApplicationActivationPolicyAccessory：只驻留菜单栏，不显示 Dock 图标。
const ACTIVATION_POLICY_ACCESSORY: i64 = 1;

/// 启动原生界面：菜单栏托盘 + 按需打开设置面板 + 安装窗口吸附监听。
pub fn run(open_settings: bool) {
    unsafe {
        let app = msg0_id(cls("NSApplication") as Id, "sharedApplication");
        msg_void1_i64(app, "setActivationPolicy:", ACTIVATION_POLICY_ACCESSORY);
        let delegate = make_delegate();
        if !delegate.is_null() {
            msg_void1_id(app, "setDelegate:", delegate);
            lock_state().delegate = Some(delegate as usize);
        }
        build_status_item(delegate);
        let snap_ready = setup_snap();
        if open_settings || !snap_ready {
            show_settings_window();
            if !snap_ready {
                let st = lock_state();
                set_status(
                    &st,
                    "未获得辅助功能权限：请在 系统设置 → 隐私与安全性 → 辅助功能 中勾选本程序后重启托盘",
                );
            }
        }
        activate();
        msg_void0(app, "run");
    }
}

/// 构造一个继承 NSObject 的委托类并注册动作方法（先分配 → 加方法 → 再注册）。
fn make_delegate() -> Id {
    unsafe {
        const CLASS_NAME: &str = "rust-fancyzones-mac-delegate";
        let class = cls(CLASS_NAME);
        let class = if class.is_null() {
            let fresh = allocate_class(CLASS_NAME, "NSObject");
            if fresh.is_null() {
                return std::ptr::null_mut();
            }
            let types = "v@:@";
            let methods: [(&str, extern "C" fn(Id, Sel, Id)); 6] = [
                ("openSettings:", action_open_settings),
                ("reloadSettings:", action_reload),
                ("saveSettings:", action_save),
                ("applyLayout:", action_apply_layout),
                ("quitApp:", action_quit),
                ("toggleChanged:", action_noop),
            ];
            for (name, imp) in methods {
                add_method(fresh, name, imp as *const () as *const c_void, types);
            }
            register_class(fresh);
            fresh
        } else {
            class
        };
        let obj = msg0_id(class as Id, "alloc");
        msg0_id(obj, "init")
    }
}

extern "C" fn action_open_settings(_this: Id, _cmd: Sel, _sender: Id) {
    show_settings_window();
}

extern "C" fn action_reload(_this: Id, _cmd: Sel, _sender: Id) {
    let mut st = lock_state();
    refresh_from_store(&mut st);
    if ax::is_trusted() {
        set_status(&st, "已从磁盘重新载入配置");
    }
}

extern "C" fn action_save(_this: Id, _cmd: Sel, _sender: Id) {
    super::panel::save_controls();
}

extern "C" fn action_apply_layout(_this: Id, _cmd: Sel, _sender: Id) {
    super::panel::apply_selected_layout();
}

extern "C" fn action_quit(_this: Id, _cmd: Sel, _sender: Id) {
    unsafe {
        let app = msg0_id(cls("NSApplication") as Id, "sharedApplication");
        msg_void1_id(app, "terminate:", std::ptr::null_mut());
    }
}

extern "C" fn action_noop(_this: Id, _cmd: Sel, _sender: Id) {}

unsafe fn activate() {
    let app = msg0_id(cls("NSApplication") as Id, "sharedApplication");
    msg_void1_bool(app, "activateIgnoringOtherApps:", true);
}

/// 检查辅助功能权限并安装吸附监听；未授权则打开系统设置对应面板。
unsafe fn setup_snap() -> bool {
    if !ax::is_trusted() {
        open_accessibility_settings();
        return false;
    }
    snap::start()
}

unsafe fn open_accessibility_settings() {
    let url = msg1_id(
        cls("NSURL") as Id,
        "URLWithString:",
        nsstring("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"),
    );
    if url.is_null() {
        return;
    }
    let workspace = msg0_id(cls("NSWorkspace") as Id, "sharedWorkspace");
    msg_void1_id(workspace, "openURL:", url);
}

unsafe fn build_status_item(delegate: Id) {
    let bar = msg0_id(cls("NSStatusBar") as Id, "systemStatusBar");
    // NSVariableStatusItemLength = -1.0
    let item = msg1_f64_id(bar, "statusItemWithLength:", -1.0);
    if item.is_null() {
        return;
    }
    let button = msg0_id(item, "button");
    msg_void1_id(button, "setTitle:", nsstring("FZ"));
    msg_void1_id(
        button,
        "setToolTip:",
        nsstring("rust-fancyzones：打开设置 / 重新载入设置 / 退出"),
    );
    let menu = msg0_id(msg0_id(cls("NSMenu") as Id, "alloc"), "init");
    add_menu_item(menu, "打开设置…", "openSettings:", delegate);
    add_menu_item(menu, "重新载入设置", "reloadSettings:", delegate);
    add_menu_item(menu, "退出", "quitApp:", delegate);
    msg_void1_id(item, "setMenu:", menu);
}

unsafe fn add_menu_item(menu: Id, title: &str, action: &str, target: Id) -> Id {
    let item = msg0_id(cls("NSMenuItem") as Id, "alloc");
    let item = msg3_id(
        item,
        "initWithTitle:action:keyEquivalent:",
        nsstring(title),
        selector(action) as Id,
        nsstring(""),
    );
    msg_void1_id(item, "setTarget:", target);
    msg_void1_id(menu, "addItem:", item);
    item
}

fn show_settings_window() {
    let existing = lock_state().window;
    unsafe {
        if let Some(ptr) = existing {
            let mut st = lock_state();
            refresh_from_store(&mut st);
            set_status(&st, "已重新载入配置");
            drop(st);
            msg_void1_id(ptr as Id, "makeKeyAndOrderFront:", std::ptr::null_mut());
            activate();
            return;
        }
        build_settings_window();
        activate();
    }
}
