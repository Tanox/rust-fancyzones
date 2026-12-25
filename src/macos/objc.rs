//! Objective-C 运行时 / CoreFoundation 的小工具：类与选择器、NSString 互转、
//! 动态加方法、CFString 与 Accessibility 字符串读取。

use std::ffi::{c_char, c_void, CStr, CString};

use super::ffi::{
    self, AXUIElementRef, CFStringRef, CFTypeRef, Class, Id, Sel, K_CF_STRING_ENCODING_UTF8,
};
use super::msg::msg1_id;

pub fn cstring(text: &str) -> CString {
    // C 字符串不能含内部 NUL，替换成空格避免截断。
    CString::new(text.replace('\0', " ")).unwrap_or_default()
}

/// 取 Objective-C 类对象（`objc_getClass`）。
pub unsafe fn cls(name: &str) -> Class {
    let c = cstring(name);
    ffi::objc_getClass(c.as_ptr())
}

/// 注册/取选择器（`sel_registerName`）。
pub unsafe fn selector(name: &str) -> Sel {
    let c = cstring(name);
    ffi::sel_registerName(c.as_ptr())
}

/// 创建 NSString（`+[NSString stringWithUTF8String:]`）。
pub unsafe fn nsstring(text: &str) -> Id {
    let c = cstring(text);
    msg1_id(
        cls("NSString") as Id,
        "stringWithUTF8String:",
        c.as_ptr() as Id,
    )
}

/// NSString -> Rust String（`UTF8String`）。
pub unsafe fn nsstring_to_utf8(ns: Id) -> String {
    if ns.is_null() {
        return String::new();
    }
    let ptr: *const c_char = super::msg::msg0_cstr(ns, "UTF8String");
    if ptr.is_null() {
        return String::new();
    }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

/// 用 `class_addMethod` 给自建类加方法；`types` 如 `"v@:@"`（void, self, _cmd, id）。
pub unsafe fn add_method(class: Class, name: &str, imp: *const c_void, types: &str) {
    let sel = selector(name);
    let types_c = cstring(types);
    let _ = ffi::class_addMethod(class, sel, imp, types_c.as_ptr());
}

/// 分配一个继承 `super_name` 的新类（尚未注册；加完方法后必须调用 `register_class`）。
pub unsafe fn allocate_class(name: &str, super_name: &str) -> Class {
    let superclass = cls(super_name);
    if superclass.is_null() {
        return std::ptr::null_mut();
    }
    let cname = cstring(name);
    ffi::objc_allocateClassPair(superclass, cname.as_ptr(), 0)
}

/// 注册由 `allocate_class` 分配的类。
pub unsafe fn register_class(class: Class) {
    if !class.is_null() {
        ffi::objc_registerClassPair(class);
    }
}

/// CFStringRef -> Rust String。
pub unsafe fn cfstring_to_string(s: CFStringRef) -> String {
    if s.is_null() {
        return String::new();
    }
    let len = ffi::CFStringGetLength(s);
    let max = ffi::CFStringGetMaximumSizeForEncoding(len, K_CF_STRING_ENCODING_UTF8) + 1;
    let mut buf = vec![0u8; max.max(1) as usize];
    let ok = ffi::CFStringGetCString(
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

/// 读取 Accessibility 字符串属性（调用方传入 AX 属性常量）。
pub unsafe fn ax_copy_string(element: AXUIElementRef, attribute: CFStringRef) -> Option<String> {
    let mut value: CFTypeRef = std::ptr::null();
    let err = ffi::AXUIElementCopyAttributeValue(element, attribute, &mut value);
    if err != 0 || value.is_null() {
        return None;
    }
    let text = cfstring_to_string(value);
    ffi::CFRelease(value);
    Some(text)
}
