//! Win32 绘图公共常量与缓存：统一字体族、DPI 换算，缓存字体/笔刷避免每次重绘现建现删 GDI 对象。

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

use crate::platform as p;

/// 面板与卡片统一字体族（消除散落的字面量）。
pub(crate) const FONT_FACE: &str = "Microsoft YaHei UI";
/// 分区覆盖层与编辑器预览里的区块编号字体族。
pub(crate) const ZONE_FONT_FACE: &str = "Segoe UI";
/// 编辑框里的等宽字体族（十六进制颜色、快捷键文本等）。
pub(crate) const MONO_FONT_FACE: &str = "Consolas";

/// 逻辑 DPI 与 96 DPI 基准的换算比例。
pub(crate) fn dpi_scale(dpi: u32) -> f32 {
    dpi as f32 / 96.0
}

/// 按 DPI 缩放逻辑像素并四舍五入。
pub(crate) fn scaled(dpi: u32, value: i32) -> i32 {
    (value as f32 * dpi_scale(dpi)).round() as i32
}

type FontCache = OnceLock<Mutex<HashMap<(u32, bool, u32), isize>>>;
type FaceFontCache = OnceLock<Mutex<HashMap<(&'static str, u32, bool, u32), isize>>>;
type GdiCache = OnceLock<Mutex<HashMap<(u32, bool), isize>>>;

/// 按字号（0.1 pt 精度）、粗体与 DPI 缓存 HFONT；缓存字体随进程存活，由系统统一回收。
pub(crate) fn cached_font(size_pt: f32, bold: bool, dpi: u32) -> HFONT {
    static CACHE: FontCache = OnceLock::new();
    let key = ((size_pt * 10.0).round() as u32, bold, dpi);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(&handle) = map.get(&key) {
            return HFONT(handle as *mut c_void);
        }
    }
    let font = p::font(FONT_FACE, size_pt, dpi, bold);
    if let Ok(mut map) = cache.lock() {
        map.insert(key, font.0 as isize);
    }
    font
}

/// 按字体族 + 字号（0.1 pt 精度）+ 粗体 + DPI 缓存 HFONT；缓存字体随进程存活，由系统统一回收。
/// 供覆盖层、编辑器预览等使用非面板字体族的绘制复用，避免每帧现建现删。
pub(crate) fn cached_font_face(face: &'static str, size_pt: f32, bold: bool, dpi: u32) -> HFONT {
    static CACHE: FaceFontCache = OnceLock::new();
    let key = (face, (size_pt * 10.0).round() as u32, bold, dpi);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(&handle) = map.get(&key) {
            return HFONT(handle as *mut c_void);
        }
    }
    let font = p::font(face, size_pt, dpi, bold);
    if let Ok(mut map) = cache.lock() {
        map.insert(key, font.0 as isize);
    }
    font
}

/// 按系统颜色值缓存笔刷或画笔，避免 `WM_DRAWITEM` 反复创建/销毁 GDI 对象。
fn cached_gdi(color: u32, pen: bool) -> HGDIOBJ {
    static CACHE: GdiCache = OnceLock::new();
    let key = (color, pen);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(&handle) = map.get(&key) {
            return HGDIOBJ(handle as *mut c_void);
        }
    }
    // SAFETY: 纯创建调用，无指针入参；失败返回 NULL 交由调用方按「不可用」跳过，
    // 成功句柄登记进进程级 CACHE，此后只在缓存命中处借用、不予释放。
    let obj: HGDIOBJ = unsafe {
        if pen {
            CreatePen(PS_SOLID, 1, COLORREF(color)).into()
        } else {
            CreateSolidBrush(COLORREF(color)).into()
        }
    };
    if let Ok(mut map) = cache.lock() {
        map.insert(key, obj.0 as isize);
    }
    obj
}

/// 画圆角矩形：复用缓存的笔与刷，颜色为 `GetSysColor` 返回值。
///
/// # Safety
/// `hdc` 必须是本线程有效且未被删除的 DC，且调用期间没有别的代码对它
/// `SelectObject`/删除；`rc` 只读借用。笔与刷画完立即选回原对象。
pub(crate) unsafe fn round_rect_colors(hdc: HDC, rc: &RECT, d: i32, fill: u32, edge: u32) {
    let pen = cached_gdi(edge, true);
    let brush = cached_gdi(fill, false);
    let old_pen = SelectObject(hdc, pen);
    let old_brush = SelectObject(hdc, brush);
    let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, d, d);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
}

/// 实心填充：建刷 → 填充 → 立即释放。GDI 创建失败时整笔跳过，
/// 不把 NULL 句柄交给 `FillRect`，也不会对 NULL 调 `DeleteObject`。
///
/// # Safety
/// `hdc` 必须是本线程有效且未被删除的 DC；`rc` 只读借用。
pub(crate) unsafe fn fill_solid(hdc: HDC, rc: &RECT, color: COLORREF) {
    solid(color, |brush| {
        let _ = FillRect(hdc, rc, brush);
    });
}

/// 实心描边（1px 框）：同样是「建-用-删」一次完成。
///
/// # Safety
/// `hdc` 必须是本线程有效且未被删除的 DC；`rc` 只读借用。
pub(crate) unsafe fn frame_solid(hdc: HDC, rc: &RECT, color: COLORREF) {
    solid(color, |brush| {
        let _ = FrameRect(hdc, rc, brush);
    });
}

/// 实心画刷的统一生命周期出口：创建成功才回调，回调结束立刻释放。
/// 需要 `SelectObject` 的场景（同时选笔/选字）仍由调用方自行管理顺序。
///
/// # Safety
/// 回调 `draw` 里若把 `brush` 选进 DC，必须在它返回前选回原对象，
/// 否则本函数返回时的 `DeleteObject` 会失败（GDI 拒绝删除已选中的对象）。
pub(crate) unsafe fn solid<F>(color: COLORREF, draw: F)
where
    F: FnOnce(HBRUSH),
{
    let brush = CreateSolidBrush(color);
    if brush.is_invalid() {
        return;
    }
    draw(brush);
    let _ = DeleteObject(brush.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_scale_uses_96_baseline() {
        assert_eq!(dpi_scale(96), 1.0);
        assert_eq!(scaled(96, 20), 20);
        assert_eq!(scaled(192, 20), 40);
    }

    /// 实心画刷的统一出口：创建成功才回调，句柄非 NULL，用完即释放（`solid` 不 panic）。
    #[test]
    fn solid_brush_runs_callback_and_releases() {
        let mut called = false;
        let mut raw = 0isize;
        // SAFETY: 测试内不选刷入任何 DC，回调只读句柄，`solid` 返回前即释放。
        unsafe {
            solid(COLORREF(0x00FF_0000), |brush| {
                called = true;
                raw = brush.0 as isize;
            });
        }
        assert!(called);
        assert_ne!(raw, 0);
    }
}
