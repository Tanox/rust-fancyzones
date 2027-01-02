//! 布局名标签：布局切换后在屏幕上短暂显示布局名。
//! 用独立的分层窗口承载（不抢焦点、点击穿透），绘制圆角背景 + 文字，到时自动隐藏。

use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::monitor::MonitorGeom;
use super::settings::Settings;

#[path = "layout_label_paint.rs"]
mod paint;
#[path = "layout_label_pos.rs"]
mod pos;
#[path = "layout_label_win.rs"]
mod win;

/// 背景圆角半径（像素）。
const CORNER: i32 = 8;

/// 标签内容与样式；绘制时读取快照，避免窗口过程里再进状态锁。
#[derive(Clone)]
struct Label {
    text: String,
    text_color: COLORREF,
    background_color: COLORREF,
    font_size: i32,
    padding: i32,
    dpi: u32,
}

static LABEL: OnceLock<Mutex<Label>> = OnceLock::new();

fn label_cell() -> &'static Mutex<Label> {
    LABEL.get_or_init(|| {
        Mutex::new(Label {
            text: String::new(),
            text_color: COLORREF(0x00FF_FFFF),
            background_color: COLORREF(0x0026_2626),
            font_size: 36,
            padding: 12,
            dpi: 96,
        })
    })
}

fn rgb(color: (u8, u8, u8)) -> COLORREF {
    COLORREF(color.0 as u32 | ((color.1 as u32) << 8) | ((color.2 as u32) << 16))
}

// 窗口生命周期（类注册、创建/隐藏、窗口过程）见 `layout_label_win.rs`，
// 九宫格锚点见 `layout_label_pos.rs`，绘制见 `layout_label_paint.rs`。

/// 显示布局名标签：定位到显示器工作区的指定锚点，`duration` 毫秒后自动隐藏。
pub fn show(text: &str, monitor: &MonitorGeom, settings: &Settings) {
    if !settings.layout_name_label_enabled || text.is_empty() {
        return;
    }
    let Some(hwnd) = win::window() else {
        return;
    };
    let dpi = monitor.dpi.max(96);
    {
        let mut cell = label_cell().lock().unwrap_or_else(|e| e.into_inner());
        cell.text = text.to_string();
        cell.text_color = rgb(settings.layout_name_label_text_color);
        cell.background_color = rgb(settings.layout_name_label_background_color);
        cell.font_size = settings.layout_name_label_font_size;
        cell.padding = settings.layout_name_label_padding;
        cell.dpi = dpi;
    }
    // SAFETY: `label_cell()` 返回的静态 `Mutex` 里存的是纯数据（字符串 + 颜色 + DPI），
    // 解锁后再用；随后的 `SetWindowLongPtrW` 只改窗口扩展样式，不涉及指针所有权。
    unsafe {
        let label = label_cell()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let font = paint::make_font(&label);
        let (text_w, text_h) = paint::measure(hwnd, font, text);
        let _ = DeleteObject(font.into());
        let padding = settings.layout_name_label_padding;
        let width = (text_w + padding * 2).max(1);
        let height = (text_h + padding * 2).max(1);
        let (x, y) = pos::anchor(
            settings.layout_name_label_placement,
            &monitor.work,
            width,
            height,
        );
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, CORNER * 2, CORNER * 2);
        // 窗口接管区域后不能再 DeleteObject
        let _ = SetWindowRgn(hwnd, Some(region), true);
        // 第二参数为色键：传 0 表示不用色键抠透明，整窗按 alpha 混合
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = SetTimer(
            Some(hwnd),
            win::TIMER_LABEL,
            settings.layout_name_label_duration.max(1) as u32,
            None,
        );
        let _ = DeleteObject(font.into());
    }
}

/// 隐藏标签（切换到别处或退出时调用）。
pub fn hide() {
    win::hide();
}
