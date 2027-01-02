//! 离屏双缓冲单测：按客户区尺寸分配、同尺寸复用、尺寸变化重建、释放后句柄清空。

use windows::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, HDC};

/// 屏幕兼容的内存 DC 充当参考 DC（无需真实窗口也能建兼容位图）。
fn reference_dc() -> HDC {
    // SAFETY: 纯创建调用，无入参；失败返回 NULL 由下面的断言暴露，不接管任何所有权。
    let dc = unsafe { CreateCompatibleDC(None) };
    assert!(!dc.0.is_null(), "参考 DC 应创建成功");
    dc
}

#[test]
fn acquires_sized_buffer_and_reuses_same_size() {
    let ref_dc = reference_dc();
    let mut buffer = super::BackBuffer::new();
    let first = buffer
        .acquire(ref_dc, 320, 240)
        .expect("320×240 位图应创建成功");
    assert!(!first.0.is_null());
    assert_eq!(buffer.size(), (320, 240));
    // 同尺寸再取复用同一块内存 DC，不重建（拖动期间每帧都走这条路径）
    let again = buffer.acquire(ref_dc, 320, 240).expect("同尺寸应复用");
    assert_eq!(first.0, again.0);
    // SAFETY: `ref_dc` 由本用例独占创建、只作参考 DC，未选入任何位图，用完释放一次。
    unsafe {
        let _ = DeleteDC(ref_dc);
    }
}

#[test]
fn rebuilds_buffer_when_client_size_changes() {
    let ref_dc = reference_dc();
    let mut buffer = super::BackBuffer::new();
    let first = buffer.acquire(ref_dc, 320, 240).expect("首次创建");
    // 窗口放大（或 DPI 变化导致重排）：位图按新尺寸重建，旧位图已释放
    let bigger = buffer.acquire(ref_dc, 1280, 720).expect("尺寸变化应重建");
    assert!(!bigger.0.is_null());
    assert_eq!(buffer.size(), (1280, 720));
    // 缩回原尺寸同样重建，不会拿着过大的旧位图继续画
    let _ = buffer.acquire(ref_dc, 160, 120).expect("缩小应重建");
    assert_eq!(buffer.size(), (160, 120));
    assert!(!first.0.is_null());
    // SAFETY: `ref_dc` 由本用例独占创建、只作参考 DC，未选入任何位图，用完释放一次。
    unsafe {
        let _ = DeleteDC(ref_dc);
    }
}

#[test]
fn release_clears_handles_and_allows_reacquire() {
    let ref_dc = reference_dc();
    let mut buffer = super::BackBuffer::new();
    let _ = buffer.acquire(ref_dc, 200, 100).expect("首次创建");
    buffer.release();
    assert_eq!(buffer.size(), (0, 0));
    // 释放后仍可重新申请（对应窗口销毁前被显式清理的路径）
    let again = buffer.acquire(ref_dc, 200, 100).expect("释放后可重建");
    assert!(!again.0.is_null());
    assert_eq!(buffer.size(), (200, 100));
    // SAFETY: `ref_dc` 由本用例独占创建、只作参考 DC，未选入任何位图，用完释放一次。
    unsafe {
        let _ = DeleteDC(ref_dc);
    }
}
