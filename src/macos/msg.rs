//! `objc_msgSend` 的强类型包装。
//! 只返回 Id / 整数 / 浮点 / 裸指针，不返回结构体（x86_64 上结构体返回要走
//! `objc_msgSend_stret`，避免踩坑）。

use std::ffi::c_char;

use super::ffi::{self, CGRect, Id, Sel};

pub unsafe fn msg0_id(obj: Id, name: &str) -> Id {
    let f: extern "C" fn(Id, Sel) -> Id = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name))
}

pub unsafe fn msg1_id(obj: Id, name: &str, a: Id) -> Id {
    let f: extern "C" fn(Id, Sel, Id) -> Id = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), a)
}

pub unsafe fn msg3_id(obj: Id, name: &str, a: Id, b: Id, c: Id) -> Id {
    let f: extern "C" fn(Id, Sel, Id, Id, Id) -> Id =
        std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), a, b, c)
}

pub unsafe fn msg1_f64_id(obj: Id, name: &str, a: f64) -> Id {
    let f: extern "C" fn(Id, Sel, f64) -> Id = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), a)
}

pub unsafe fn msg1_rect_id(obj: Id, name: &str, rect: CGRect) -> Id {
    let f: extern "C" fn(Id, Sel, CGRect) -> Id =
        std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), rect)
}

pub unsafe fn msg2_rect_bool_id(obj: Id, name: &str, rect: CGRect, flag: bool) -> Id {
    let f: extern "C" fn(Id, Sel, CGRect, bool) -> Id =
        std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), rect, flag)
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
        std::mem::transmute(ffi::objc_msgSend as *const ());
    f(
        obj,
        super::objc::selector(name),
        rect,
        style,
        backing,
        defer,
    )
}

pub unsafe fn msg_void0(obj: Id, name: &str) {
    let f: extern "C" fn(Id, Sel) = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name))
}

pub unsafe fn msg_void1_id(obj: Id, name: &str, a: Id) {
    let f: extern "C" fn(Id, Sel, Id) = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), a)
}

pub unsafe fn msg_void1_i64(obj: Id, name: &str, a: i64) {
    let f: extern "C" fn(Id, Sel, i64) = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), a)
}

pub unsafe fn msg_void1_bool(obj: Id, name: &str, a: bool) {
    let f: extern "C" fn(Id, Sel, bool) = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), a)
}

pub unsafe fn msg_void1_rect(obj: Id, name: &str, rect: CGRect) {
    let f: extern "C" fn(Id, Sel, CGRect) = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name), rect)
}

pub unsafe fn msg0_i64(obj: Id, name: &str) -> i64 {
    let f: extern "C" fn(Id, Sel) -> i64 = std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name))
}

pub unsafe fn msg0_cstr(obj: Id, name: &str) -> *const c_char {
    let f: extern "C" fn(Id, Sel) -> *const c_char =
        std::mem::transmute(ffi::objc_msgSend as *const ());
    f(obj, super::objc::selector(name))
}
