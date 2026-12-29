//! 窗口吸附：监听全局鼠标松开事件，找到光标下的窗口，按光标所在显示器的布局绑定
//! 把窗口移到对应分区（Accessibility 写 AXPosition/AXSize）。

use std::ffi::c_void;
use std::panic::AssertUnwindSafe;

use crate::layout_assignments;
use crate::zone_geometry;

use super::ax;
use super::displays;
use super::ffi::{self, AXUIElementRef, CGPoint, CGRect};

const CG_EVENT_LEFT_MOUSE_UP: u32 = 2;
const EVENT_MASK_LEFT_MOUSE_UP: u64 = 1 << CG_EVENT_LEFT_MOUSE_UP;
const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT_EVENT_TAP: u32 = 0;
const EVENT_TAP_OPTION_DEFAULT: u32 = 0;

/// 吸附成功后窗口与目标分区的容差（点），避免重复写同一位置。
const FRAME_TOLERANCE: f64 = 2.0;

/// 安装全局鼠标松开监听；未授予辅助功能权限或创建事件 tap 失败时返回 false。
pub fn start() -> bool {
    unsafe {
        if !ax::is_trusted() {
            return false;
        }
        let tap = ffi::CGEventTapCreate(
            SESSION_EVENT_TAP,
            HEAD_INSERT_EVENT_TAP,
            EVENT_TAP_OPTION_DEFAULT,
            EVENT_MASK_LEFT_MOUSE_UP,
            on_event,
            std::ptr::null_mut(),
        );
        if tap.is_null() {
            return false;
        }
        // run loop 持有 source、source 持有 port，加入 common modes 后无需额外保活。
        let source = ffi::CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        if source.is_null() {
            ffi::CFRelease(tap as ffi::CFTypeRef);
            return false;
        }
        let run_loop = ffi::CFRunLoopGetCurrent();
        ffi::CFRunLoopAddSource(run_loop, source, ffi::kCFRunLoopCommonModes);
        ffi::CFRelease(source as ffi::CFTypeRef);
        ffi::CGEventTapEnable(tap, true);
        true
    }
}

/// 事件 tap 回调：只在左键松开时处理，且绝不把 panic 展开到 C 栈。
/// 注意 release 构建为 `panic = "abort"`（见 `Cargo.toml`），panic 会直接终止进程，
/// `catch_unwind` 在此只起「不把 unwinding 落进 C 栈」的兜底作用；真正的防线是回调内不 panic。
extern "C" fn on_event(
    _proxy: ffi::CGEventTapProxy,
    event_type: u32,
    event: ffi::CGEventRef,
    _user_info: *mut c_void,
) -> ffi::CGEventRef {
    if event_type == CG_EVENT_LEFT_MOUSE_UP && !event.is_null() {
        let _ = std::panic::catch_unwind(AssertUnwindSafe(|| unsafe {
            let point = ffi::CGEventGetLocation(event);
            handle_mouse_up(point);
        }));
    }
    event
}

/// 处理一次鼠标松开：光标点 → 显示器 → 分区 → 调整窗口矩形。
pub unsafe fn handle_mouse_up(cursor: CGPoint) {
    let Some(window) = ax::window_at_point(cursor.x, cursor.y) else {
        return;
    };
    snap_window(window, cursor);
    ffi::CFRelease(window);
}

unsafe fn snap_window(window: AXUIElementRef, cursor: CGPoint) {
    let list = displays::active();
    let Some(display) = displays::find_at(&list, cursor.x, cursor.y) else {
        return;
    };
    let Some(assignment) = layout_assignments::find_for_display(&displays::display_id(display.id))
    else {
        return;
    };
    if assignment.zones.is_empty() {
        return;
    }
    let bounds = display.bounds;
    let width = bounds.size.width.max(1.0);
    let height = bounds.size.height.max(1.0);
    let nx = ((cursor.x - bounds.origin.x) / width) as f32;
    let ny = ((cursor.y - bounds.origin.y) / height) as f32;
    let Some(index) = zone_geometry::zone_at(&assignment.zones, nx, ny) else {
        return;
    };
    let (x, y, w, h) = zone_geometry::zone_pixel_rect(
        bounds.origin.x.round() as i32,
        bounds.origin.y.round() as i32,
        width.round() as i32,
        height.round() as i32,
        &assignment.zones[index],
    );
    let target = CGRect::new(x.round(), y.round(), w.round(), h.round());
    if let Some(current) = ax::window_frame(window) {
        let close = (current.origin.x - target.origin.x).abs() < FRAME_TOLERANCE
            && (current.origin.y - target.origin.y).abs() < FRAME_TOLERANCE
            && (current.size.width - target.size.width).abs() < FRAME_TOLERANCE
            && (current.size.height - target.size.height).abs() < FRAME_TOLERANCE;
        if close {
            return;
        }
    }
    let _ = ax::set_window_frame(window, target);
}
