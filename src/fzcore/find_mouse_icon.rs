//! 16 种系统标准光标的原始源图预加载：在隐藏系统光标之前用 `LoadCursorW` 取共享句柄，
//! `GetIconInfo` 读尺寸与热点，`DrawIconEx` 1:1 绘进 32 位 DIB 后拷出紧凑的预乘 BGRA 像素。
//! 隐藏期间系统光标已被替换成全透明替身，源图只能提前取好；会话按槽位取用做 CPU 重采样。
//! GDI 读取与像素拷出在 `find_mouse_icon_capture`，本模块只管槽位编排与箭头兜底。

use super::canvas::Canvas;
use super::cursor_ids::{ARROW_SLOT, CURSOR_IDS};

#[path = "find_mouse_icon_capture.rs"]
mod capture;
use capture::{capture as capture_image, load, metrics_or_default};

/// 一种光标的原始源图：紧凑 BGRA 预乘 alpha（行距 = `width × 4`）。
pub(crate) struct SourceImage {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) hot_x: i32,
    pub(crate) hot_y: i32,
    pub(crate) pixels: Vec<u8>,
}

impl SourceImage {
    /// 复制一份同内容源图（个别槽位取图失败时用箭头兜底，槽位下标不缩位）。
    fn duplicate(&self) -> SourceImage {
        SourceImage {
            width: self.width,
            height: self.height,
            hot_x: self.hot_x,
            hot_y: self.hot_y,
            pixels: self.pixels.clone(),
        }
    }
}

/// 16 种光标的源图集合（下标 = 槽位号，长度恒为 `CURSOR_IDS.len()`）。
pub(crate) struct Sources {
    images: Vec<SourceImage>,
    handles: Vec<isize>,
}

impl Sources {
    /// 槽位对应的源图（越界返回 `None`）。
    pub(crate) fn image(&self, slot: usize) -> Option<&SourceImage> {
        self.images.get(slot)
    }

    /// 源图数量（恒为槽位表长度，供形状切换校验）。
    pub(crate) fn count(&self) -> usize {
        self.images.len()
    }

    /// 尚未隐藏时按共享句柄反查槽位（`GetCursorInfo` 给的正是系统光标的共享句柄）。
    pub(crate) fn slot_of_handle(&self, raw: isize) -> Option<usize> {
        (raw != 0)
            .then(|| self.handles.iter().position(|h| *h == raw))
            .flatten()
    }
}

/// 预加载全部 16 种系统光标：须在隐藏系统光标之前调用。
/// 箭头槽取图失败视为整体失败（没有兜底源图）；个别其它槽位失败时用箭头图占位，槽位下标不缩位。
pub(crate) fn preload() -> Option<Sources> {
    // SAFETY: `load` 只按系统光标 id 取当前 HCURSOR（共享句柄，不归本模块所有）；
    // `metrics_or_default` 对取不到图的情况给默认尺寸，全程不解引用任何外部指针。
    unsafe {
        let handles: Vec<isize> = CURSOR_IDS.iter().map(|id| load(*id)).collect();
        let metrics: Vec<(i32, i32, i32, i32)> =
            handles.iter().map(|raw| metrics_or_default(*raw)).collect();
        let max_w = metrics.iter().map(|m| m.0).max().unwrap_or(32).max(1);
        let max_h = metrics.iter().map(|m| m.1).max().unwrap_or(32).max(1);
        let mut scratch = Canvas::new(max_w, max_h)?;
        let mut captured: Vec<Option<SourceImage>> = Vec::with_capacity(CURSOR_IDS.len());
        for (raw, m) in handles.iter().zip(metrics.iter()) {
            captured.push(capture_image(*raw, *m, &mut scratch));
        }
        let arrow = captured[ARROW_SLOT].take()?;
        let mut images = Vec::with_capacity(CURSOR_IDS.len());
        images.push(arrow);
        for cell in captured.iter_mut().skip(1) {
            let image = match cell.take() {
                Some(img) => img,
                None => images[ARROW_SLOT].duplicate(),
            };
            images.push(image);
        }
        Some(Sources { images, handles })
    }
}

#[cfg(test)]
#[path = "find_mouse_icon_tests.rs"]
mod tests;
