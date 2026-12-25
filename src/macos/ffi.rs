//! macOS 原生桥接的 C / Objective-C 声明（不引入第三方 crate，直接 FFI）。
//! 仅 `target_os = "macos"` 编译；链接属性用 `cfg_attr` 包裹，方便在非 macOS 上只做类型检查。

#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use std::ffi::{c_char, c_void, CStr, CString};

pub type Id = *mut c_void;
pub type Sel = *mut c_void;
pub type Class = *mut c_void;
pub type CFTypeRef = *const c_void;
pub type CFStringRef = *const c_void;
pub type CFArrayRef = *const c_void;
pub type CFIndex = isize;
pub type CFTypeID = usize;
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
pub type CGEventTapCallBack =
    extern "C" fn(proxy: CGEventTapProxy, type_: u32, event: CGEventRef, user_info: *mut c_void) -> CGEventRef;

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
// Objective-C 运行时 + AppKit（框架链接放在同一 extern 块上）
// ---------------------------------------------------------------------------

#[cfg_attr(target_os = "macos", link(name = "objc"))]
#[cfg_attr(target_os = "macos", link(name = "AppKit", kind = "framework"))]
extern "C" {
    fn objc_getClass(name: *const c_char) -> Class;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn class_addMethod(cls: Class, name: Sel, imp: *const c_void, types: *const c_char) -> bool;
    fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra_bytes: usize) -> Class;
    fn objc_registerClassPair(cls: Class);
    fn objc_msgSend();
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
    pub fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
    pub fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: CFIndex) -> *const c_void;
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
    pub fn CGMainDisplayID() -> CGDirectDisplayID;
    pub fn CGGetActiveDisplayList(
        max_displays: u32,
        active_displays: *mut CGDirectDisplayID,
        display_count: *mut u32,
    ) -> CGError;
    pub fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
    pub fn CGDisplayIsMain(display: CGDirectDisplayID) -> u32;
    pub fn CGDisplayIsActive(display: CGDirectDisplayID) -> u32;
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

#[cfg_attr(target_os = "macos", link(name = "ApplicationServices", kind = "framework"))]
extern "C" {
    pub fn AXIsProcessTrusted() -> Boolean;
    pub fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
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

    pub static kAXPositionAttribute: CFStringRef;
    pub static kAXSizeAttribute: CFStringRef;
    pub static kAXRoleAttribute: CFStringRef;
    pub static kAXParentAttribute: CFStringRef;
    pub static kAXTitleAttribute: CFStringRef;
    pub static kAXWindowsAttribute: CFStringRef;
    pub static kAXMinimizedAttribute: CFStringRef;
    pub static kAXFocusedWindowAttribute: CFStringRef;
}

// ---------------------------------------------------------------------------
// 通用小工具
// ---------------------------------------------------------------------------

pub fn cstring(text: &str) -> CString {
    // C 字符串不能含内部 NUL，替换成空格避免截断。
    CString::new(text.replace('\0', " ")).unwrap_or_default()
}

/// 取 Objective-C 类对象（`objc_getClass`）。
pub unsafe fn cls(name: &str) -> Class {
    let c = cstring(name);
    objc_getClass(c.as_ptr())
}

/// 注册/取选择器（`sel_registerName`）。
pub unsafe fn selector(name: &str) -> Sel {
    let c = cstring(name);
    sel_registerName(c.as_ptr())
}

/// 创建 NSString（`+[NSString stringWithUTF8String:]`）。
pub unsafe fn nsstring(text: &str) -> Id {
    let c = cstring(text);
    msg1_id(cls("NSString") as Id, "stringWithUTF8String:", c.as_ptr() as Id)
}

/// NSString -> Rust String（`UTF8String`）。
pub unsafe fn nsstring_to_utf8(ns: Id) -> String {
    if ns.is_null() {
        return String::new();
    }
    let ptr: *const c_char = msg0_cstr(ns, "UTF8String");
    if ptr.is_null() {
        return String::new();
    }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

/// 用 `class_addMethod` 给自建类加方法；`types` 如 `"v@:@"`（void, self, _cmd, id）。
pub unsafe fn add_method(class: Class, name: &str, imp: *const c_void, types: &str) {
    let sel = selector(name);
    let types_c = cstring(types);
    let _ = class_addMethod(class, sel, imp, types_c.as_ptr());
}

/// 新建一个继承 NSObject 的委托类（已存在则直接取回）。
pub unsafe fn make_delegate_class(name: &str) -> Class {
    let existing = cls(name);
    if !existing.is_null() {
        return existing;
    }
    let superclass = cls("NSObject");
    let cname = cstring(name);
    let new_class = objc_allocateClassPair(superclass, cname.as_ptr(), 0);
    if !new_class.is_null() {
        objc_registerClassPair(new_class);
    }
    new_class
}

/// CFStringRef <-> Rust String。
pub unsafe fn cfstring(text: &str) -> CFStringRef {
    let c = cstring(text);
    CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), K_CF_STRING_ENCODING_UTF8)
}

pub unsafe fn cfstring_to_string(s: CFStringRef) -> String {
    if s.is_null() {
        return String::new();
    }
    let len = CFStringGetLength(s);
    let max = CFStringGetMaximumSizeForEncoding(len, K_CF_STRING_ENCODING_UTF8) + 1;
    let mut buf = vec![0u8; max.max(1) as usize];
    let ok = CFStringGetCString(
        s,
        buf.as_mut_ptr() as *mut c_char,
        max,
        K_CF_STRING_ENCODING_UTF8,
    );
    if ok != 0 {
        CStr::from_ptr(buf.as_ptr() as *const c_char)
            .to_string_lossy()
            .into_owned()
    } else {
        String::new()
    }
}

/// 读取 Accessibility 字符串属性（调用方负责传入 CFStringRef 属性常量）。
pub unsafe fn ax_copy_string(element: AXUIElementRef, attribute: CFStringRef) -> Option<String> {
    let mut value: CFTypeRef = std::ptr::null();
    let err = AXUIElementCopyAttributeValue(element, attribute, &mut value);
    if err != 0 || value.is_null() {
        return None;
    }
    let text = cfstring_to_string(value);
    CFRelease(value);
    Some(text)
}

// ---------------------------------------------------------------------------
// objc_msgSend 的强类型包装（只用返回 Id / 整数 / 浮点，不返回结构体：
// x86_64 上结构体返回要走 objc_msgSend_stret，避免踩坑）
// ---------------------------------------------------------------------------

pub unsafe fn msg0_id(obj: Id, name: &str) -> Id {
    let f: extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name))
}

pub unsafe fn msg1_id(obj: Id, name: &str, a: Id) -> Id {
    let f: extern "C" fn(Id, Sel, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a)
}

pub unsafe fn msg2_id(obj: Id, name: &str, a: Id, b: Id) -> Id {
    let f: extern "C" fn(Id, Sel, Id, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a, b)
}

pub unsafe fn msg3_id(obj: Id, name: &str, a: Id, b: Id, c: Id) -> Id {
    let f: extern "C" fn(Id, Sel, Id, Id, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a, b, c)
}

pub unsafe fn msg1_f64_id(obj: Id, name: &str, a: f64) -> Id {
    let f: extern "C" fn(Id, Sel, f64) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a)
}

pub unsafe fn msg1_rect_id(obj: Id, name: &str, rect: CGRect) -> Id {
    let f: extern "C" fn(Id, Sel, CGRect) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), rect)
}

pub unsafe fn msg2_rect_bool_id(obj: Id, name: &str, rect: CGRect, flag: bool) -> Id {
    let f: extern "C" fn(Id, Sel, CGRect, bool) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), rect, flag)
}

pub unsafe fn msg_init_window(
    obj: Id,
    name: &str,
    rect: CGRect,
    style: u64,
    backing: u64,
    defer: bool,
) -> Id {
    let f: extern "C" fn(Id, Sel, CGRect, u64, u64, bool) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), rect, style, backing, defer)
}

pub unsafe fn msg_void0(obj: Id, name: &str) {
    let f: extern "C" fn(Id, Sel) = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name))
}

pub unsafe fn msg_void1_id(obj: Id, name: &str, a: Id) {
    let f: extern "C" fn(Id, Sel, Id) = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a)
}

pub unsafe fn msg_void2_id(obj: Id, name: &str, a: Id, b: Id) {
    let f: extern "C" fn(Id, Sel, Id, Id) = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a, b)
}

pub unsafe fn msg_void1_i64(obj: Id, name: &str, a: i64) {
    let f: extern "C" fn(Id, Sel, i64) = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a)
}

pub unsafe fn msg_void1_bool(obj: Id, name: &str, a: bool) {
    let f: extern "C" fn(Id, Sel, bool) = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), a)
}

pub unsafe fn msg_void1_rect(obj: Id, name: &str, rect: CGRect) {
    let f: extern "C" fn(Id, Sel, CGRect) = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name), rect)
}

pub unsafe fn msg0_i64(obj: Id, name: &str) -> i64 {
    let f: extern "C" fn(Id, Sel) -> i64 = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name))
}

pub unsafe fn msg0_bool(obj: Id, name: &str) -> bool {
    let f: extern "C" fn(Id, Sel) -> i8 = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name)) != 0
}

pub unsafe fn msg0_cstr(obj: Id, name: &str) -> *const c_char {
    let f: extern "C" fn(Id, Sel) -> *const c_char = std::mem::transmute(objc_msgSend as *const ());
    f(obj, selector(name))
}
