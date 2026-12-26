//! Accessibility 窗口操作：辅助功能权限检查、按屏幕坐标找窗口、读写窗口位置与大小。

use std::ffi::c_void;
use std::sync::OnceLock;

use super::ffi::{self, AXUIElementRef, CFTypeRef, CGPoint, CGRect, CGSize};
use super::objc;

/// 惰性创建并缓存 AX 属性名 CFString（使用运行时构造，规避 kAX*Attribute 数据符号链接问题）。
fn cached_attr(slot: &OnceLock<usize>, name: &'static [u8]) -> ffi::CFStringRef {
    *slot.get_or_init(|| unsafe { ffi::ax_attribute(name) } as usize) as ffi::CFStringRef
}

fn attr_role() -> ffi::CFStringRef {
    static CACHE: OnceLock<usize> = OnceLock::new();
    cached_attr(&CACHE, b"AXRole\0")
}

fn attr_parent() -> ffi::CFStringRef {
    static CACHE: OnceLock<usize> = OnceLock::new();
    cached_attr(&CACHE, b"AXParent\0")
}

fn attr_position() -> ffi::CFStringRef {
    static CACHE: OnceLock<usize> = OnceLock::new();
    cached_attr(&CACHE, b"AXPosition\0")
}

fn attr_size() -> ffi::CFStringRef {
    static CACHE: OnceLock<usize> = OnceLock::new();
    cached_attr(&CACHE, b"AXSize\0")
}

/// 是否已获得「隐私与安全性 → 辅助功能」权限。
pub fn is_trusted() -> bool {
    unsafe { ffi::AXIsProcessTrusted() != 0 }
}

/// 按屏幕全局坐标（左上角原点，y 向下）找该点下最上层的窗口元素。
/// 返回的元素带 +1 引用计数，调用方需负责 `CFRelease`。
pub unsafe fn window_at_point(x: f64, y: f64) -> Option<AXUIElementRef> {
    let system = ffi::AXUIElementCreateSystemWide();
    if system.is_null() {
        return None;
    }
    let mut element: AXUIElementRef = std::ptr::null();
    let err = ffi::AXUIElementCopyElementAtPosition(system, x as f32, y as f32, &mut element);
    ffi::CFRelease(system);
    if err != 0 || element.is_null() {
        return None;
    }
    // 系统返回的是光标下的具体控件（文本区/按钮等），沿 AXParent 向上找到 AXWindow。
    let mut current = element;
    for _ in 0..16 {
        if let Some(role) = objc::ax_copy_string(current, attr_role()) {
            if role == "AXWindow" {
                return Some(current);
            }
        }
        let mut parent: CFTypeRef = std::ptr::null();
        let ok = ffi::AXUIElementCopyAttributeValue(current, attr_parent(), &mut parent);
        ffi::CFRelease(current);
        if ok != 0 || parent.is_null() {
            return None;
        }
        current = parent;
    }
    ffi::CFRelease(current);
    None
}

/// 读取窗口的屏幕矩形（AXPosition + AXSize）。
pub unsafe fn window_frame(window: AXUIElementRef) -> Option<CGRect> {
    let mut pos: CFTypeRef = std::ptr::null();
    if ffi::AXUIElementCopyAttributeValue(window, attr_position(), &mut pos) != 0 || pos.is_null() {
        return None;
    }
    let mut size: CFTypeRef = std::ptr::null();
    let size_err = ffi::AXUIElementCopyAttributeValue(window, attr_size(), &mut size);
    if size_err != 0 || size.is_null() {
        ffi::CFRelease(pos);
        return None;
    }
    let mut point = CGPoint::default();
    let mut dims = CGSize::default();
    let ok_point = ffi::AXValueGetValue(
        pos,
        ffi::AX_VALUE_CGPOINT,
        &mut point as *mut CGPoint as *mut c_void,
    ) != 0;
    let ok_size = ffi::AXValueGetValue(
        size,
        ffi::AX_VALUE_CGSIZE,
        &mut dims as *mut CGSize as *mut c_void,
    ) != 0;
    ffi::CFRelease(pos);
    ffi::CFRelease(size);
    if ok_point && ok_size {
        Some(CGRect {
            origin: point,
            size: dims,
        })
    } else {
        None
    }
}

/// 把窗口移动到指定屏幕矩形：先改尺寸再定位置，避免缩放时原点被系统挪动。
pub unsafe fn set_window_frame(window: AXUIElementRef, frame: CGRect) -> bool {
    let point = frame.origin;
    let dims = frame.size;
    let pos_value = ffi::AXValueCreate(
        ffi::AX_VALUE_CGPOINT,
        &point as *const CGPoint as *const c_void,
    );
    let size_value = ffi::AXValueCreate(
        ffi::AX_VALUE_CGSIZE,
        &dims as *const CGSize as *const c_void,
    );
    if pos_value.is_null() || size_value.is_null() {
        if !pos_value.is_null() {
            ffi::CFRelease(pos_value);
        }
        if !size_value.is_null() {
            ffi::CFRelease(size_value);
        }
        return false;
    }
    let resize_err = ffi::AXUIElementSetAttributeValue(window, attr_size(), size_value);
    let move_err = ffi::AXUIElementSetAttributeValue(window, attr_position(), pos_value);
    ffi::CFRelease(pos_value);
    ffi::CFRelease(size_value);
    resize_err == 0 && move_err == 0
}
