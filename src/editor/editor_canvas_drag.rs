//! 画布拖拽状态与预览像素 ↔ 参考坐标换算（编辑器单实例，拖拽态保存在模块内）。

use std::sync::{Mutex, MutexGuard};

use windows::Win32::Foundation::{LPARAM, RECT};

use super::canvas::{Anchor, CanvasInfo, CanvasZone};

/// 缩放手柄在预览区的逻辑命中半径（像素）。
const HANDLE_PX: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Move,
    Resize(Anchor),
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    pub(super) zone: usize,
    pub(super) mode: Mode,
    pub(super) start: (i32, i32),
    pub(super) origin: CanvasZone,
}

static DRAG: Mutex<Option<Drag>> = Mutex::new(None);

pub(super) fn drag() -> MutexGuard<'static, Option<Drag>> {
    DRAG.lock().unwrap_or_else(|e| e.into_inner())
}

/// 鼠标消息 `lParam` 低/高 16 位取有符号坐标。
pub(super) fn point(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

/// 预览区像素坐标 → 画布参考坐标（浮点往返取整）。
pub(super) fn to_ref(work: RECT, info: &CanvasInfo, x: i32, y: i32) -> Option<(i32, i32)> {
    let w = work.right - work.left;
    let h = work.bottom - work.top;
    if w <= 0 || h <= 0 {
        return None;
    }
    let rx = ((x - work.left) as f32 * info.ref_w as f32 / w as f32).round() as i32;
    let ry = ((y - work.top) as f32 * info.ref_h as f32 / h as f32).round() as i32;
    Some((rx, ry))
}

/// 预览像素手柄半径换算为参考坐标半径（至少 1）。
pub(super) fn handle_radius(work: RECT, info: &CanvasInfo) -> i32 {
    let w = (work.right - work.left).max(1);
    ((HANDLE_PX as f32 * info.ref_w as f32 / w as f32).ceil() as i32).max(1)
}
