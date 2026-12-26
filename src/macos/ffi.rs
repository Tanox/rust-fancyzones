//! macOS 原生桥接的 C / Objective-C 外部声明（不引入第三方 crate，直接 FFI）。
//! 仅 `target_os = "macos"` 编译；链接属性用 `cfg_attr` 包裹，便于非 macOS 上只做类型检查。

#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use std::ffi::{c_char, c_void};

pub type Id = *mut c_void;
pub type Sel = *mut c_void;
pub type Class = *mut c_void;
pub type CFTypeRef = *const c_void;
pub type CFStringRef = *const c_void;
pub type CFIndex = isize;
pub type Boolean = u8;
pub type CGDirectDisplayID = u32;
pub type CGError = i32;
pub type AXError = i32;
pub type AXUIElementRef = *const c_void;
pub type CFMachPortRef = *mut c_void;
pub type CFRunLoopSourceRef = *mut c_void;
pub type CFRunLoopRef = *mut c_void;
pub type CGEventRef = *mut c_void;
pub type CGEventTapProxy = *mut c_void;
pub type CGEventTapCallBack = extern "C" fn(
    proxy: CGEventTapProxy,
    type_: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

pub const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

/// AXValueType 枚举：CGPoint = 1，CGSize = 2。
pub const AX_VALUE_CGPOINT: u32 = 1;
pub const AX_VALUE_CGSIZE: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CGPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CGSize {
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CGRect {
    pub origin: CGPoint,
    pub size: CGSize,
}

impl CGRect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: CGPoint { x, y },
            size: CGSize { width, height },
        }
    }
}

// ---------------------------------------------------------------------------
// Objective-C 运行时 + AppKit
// ---------------------------------------------------------------------------

#[cfg_attr(target_os = "macos", link(name = "objc"))]
#[cfg_attr(target_os = "macos", link(name = "AppKit", kind = "framework"))]
extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Class;
    pub fn sel_registerName(name: *const c_char) -> Sel;
    pub fn class_addMethod(cls: Class, name: Sel, imp: *const c_void, types: *const c_char)
        -> bool;
    pub fn objc_allocateClassPair(
        superclass: Class,
        name: *const c_char,
        extra_bytes: usize,
    ) -> Class;
    pub fn objc_registerClassPair(cls: Class);
    pub fn objc_msgSend();
}

// ---------------------------------------------------------------------------
// CoreFoundation
// ---------------------------------------------------------------------------

#[cfg_attr(target_os = "macos", link(name = "CoreFoundation", kind = "framework"))]
extern "C" {
    pub fn CFRelease(cf: CFTypeRef);
    pub fn CFStringCreateWithCString(
        alloc: *const c_void,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    pub fn CFStringGetLength(s: CFStringRef) -> CFIndex;
    pub fn CFStringGetMaximumSizeForEncoding(length: CFIndex, encoding: u32) -> CFIndex;
    pub fn CFStringGetCString(
        s: CFStringRef,
        buffer: *mut c_char,
        buffer_size: CFIndex,
        encoding: u32,
    ) -> Boolean;
    pub fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    pub fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    pub fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: CFIndex,
    ) -> CFRunLoopSourceRef;
    pub static kCFRunLoopCommonModes: CFStringRef;
}

// ---------------------------------------------------------------------------
// CoreGraphics（Quartz）
// ---------------------------------------------------------------------------

#[cfg_attr(target_os = "macos", link(name = "CoreGraphics", kind = "framework"))]
extern "C" {
    pub fn CGGetActiveDisplayList(
        max_displays: u32,
        active_displays: *mut CGDirectDisplayID,
        display_count: *mut u32,
    ) -> CGError;
    pub fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
    pub fn CGDisplayIsMain(display: CGDirectDisplayID) -> u32;
    pub fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
    pub fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    pub fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
}

// ---------------------------------------------------------------------------
// ApplicationServices（Accessibility）
// ---------------------------------------------------------------------------

#[cfg_attr(
    target_os = "macos",
    link(name = "ApplicationServices", kind = "framework")
)]
extern "C" {
    pub fn AXIsProcessTrusted() -> Boolean;
    pub fn AXUIElementCreateSystemWide() -> AXUIElementRef;
    pub fn AXUIElementCopyAttributeValue(
        element: AXUIElementRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> AXError;
    pub fn AXUIElementSetAttributeValue(
        element: AXUIElementRef,
        attribute: CFStringRef,
        value: CFTypeRef,
    ) -> AXError;
    pub fn AXUIElementCopyElementAtPosition(
        application: AXUIElementRef,
        x: f32,
        y: f32,
        element: *mut AXUIElementRef,
    ) -> AXError;
    pub fn AXValueCreate(value_type: u32, value: *const c_void) -> CFTypeRef;
    pub fn AXValueGetValue(value: CFTypeRef, value_type: u32, out: *mut c_void) -> Boolean;
}

/// 创建 AX 属性名字符串（如 `b"AXRole\0"` 等价于 `kAXRoleAttribute`）。
/// 不用 `extern static kAX*Attribute`：那些数据符号在 arm64 链接时无法从 ApplicationServices 解析，
/// 改为通过 CoreFoundation 运行时构造同值 CFString，避免依赖它们的数据符号导出。
pub unsafe fn ax_attribute(name: &'static [u8]) -> CFStringRef {
    CFStringCreateWithCString(
        std::ptr::null(),
        name.as_ptr() as *const c_char,
        K_CF_STRING_ENCODING_UTF8,
    )
}
