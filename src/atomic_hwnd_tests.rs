//! `atomic_hwnd.rs` 的单测：空槽、存取往返、清空、无效句柄拒绝与热路径读取。

use core::ffi::c_void;
use windows::Win32::Foundation::HWND;

use super::AtomicHwnd;

/// 伪造句柄（非 0 但必然不是有效窗口）。
fn fake_handle(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}

#[test]
fn new_is_zero_and_get_is_none() {
    let slot = AtomicHwnd::new();
    assert_eq!(slot.raw().0 as isize, 0);
    assert!(slot.get().is_none());
    assert!(slot.get_unchecked().is_none());
}

#[test]
fn set_then_raw_roundtrip() {
    let slot = AtomicHwnd::new();
    let hwnd = fake_handle(0x1234);
    slot.set(hwnd);
    assert_eq!(slot.raw().0, hwnd.0);
    assert_eq!(slot.raw().0 as isize, 0x1234);
    // 再次写入覆盖旧值
    let other = fake_handle(0x5678);
    slot.set(other);
    assert_eq!(slot.raw().0, other.0);
}

#[test]
fn clear_makes_get_none() {
    let slot = AtomicHwnd::new();
    slot.set(fake_handle(0x2468));
    assert!(slot.get_unchecked().is_some());
    slot.clear();
    assert_eq!(slot.raw().0 as isize, 0);
    assert!(slot.get_unchecked().is_none());
    assert!(slot.get().is_none());
}

#[test]
fn get_rejects_invalid_handle() {
    let slot = AtomicHwnd::new();
    slot.set(fake_handle(1));
    // raw 保留原值，get 因 IsWindow 为假而返回 None
    assert_eq!(slot.raw().0 as isize, 1);
    assert!(slot.get().is_none());
}

#[test]
fn get_unchecked_returns_nonzero_handle() {
    let slot = AtomicHwnd::new();
    let hwnd = fake_handle(1);
    slot.set(hwnd);
    assert_eq!(slot.get_unchecked().map(|h| h.0), Some(hwnd.0));
}
