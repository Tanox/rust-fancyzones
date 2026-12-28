//! 布局名标签：布局切换后在屏幕上短暂显示布局名。
//! 用独立的分层窗口承载（不抢焦点、点击穿透），绘制圆角背景 + 文字，到时自动隐藏。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::monitor::MonitorGeom;
use super::rect::RectExt;
use super::settings::Settings;

/// 标签自绘窗口的计时器 id：到时自动隐藏。
const TIMER_LABEL: usize = 1;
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

static CLASS_READY: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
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

/// 九宫格锚点：0 左上、1 顶部居中、2 右上、3 左中、4 居中、5 右中、6 左下、7 底部居中、8 右下。
/// 返回标签窗口左上角在屏幕坐标中的位置。
fn anchor(placement: i32, work: &RECT, width: i32, height: i32) -> (i32, i32) {
    let (col, row) = match placement.clamp(0, 8) {
        0 => (0, 0),
        1 => (1, 0),
        2 => (2, 0),
        3 => (0, 1),
        4 => (1, 1),
        5 => (2, 1),
        6 => (0, 2),
        7 => (1, 2),
        _ => (2, 2),
    };
    let x = match col {
        0 => work.left,
        1 => work.left + (work.width() - width) / 2,
        _ => work.left + work.width() - width,
    };
    let y = match row {
        0 => work.top,
        1 => work.top + (work.height() - height) / 2,
        _ => work.top + work.height() - height,
    };
    (x, y)
}

fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide("FancyZones_LayoutNameLabel");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(label_proc),
            hInstance: HINSTANCE(instance.0),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(name.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return false;
        }
        CLASS_READY.store(true, Ordering::Release);
        true
    }
}

/// 创建（或复用）标签窗口；返回句柄。
fn window() -> Option<HWND> {
    let existing = WINDOW.load(Ordering::Acquire);
    if existing != 0 {
        let hwnd = HWND(existing as *mut c_void);
        if unsafe { IsWindow(Some(hwnd)).as_bool() } {
            return Some(hwnd);
        }
    }
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return None;
        };
        let class = platform::wide("FancyZones_LayoutNameLabel");
        let title = platform::wide("FancyZones_LayoutNameLabel");
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE;
        let Ok(hwnd) = CreateWindowExW(
            ex,
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(HINSTANCE(instance.0)),
            None,
        ) else {
            return None;
        };
        WINDOW.store(hwnd.0 as isize, Ordering::Release);
        Some(hwnd)
    }
}

/// 量出文字尺寸（像素）。
unsafe fn measure(hwnd: HWND, font: HFONT, text: &str) -> (i32, i32) {
    let hdc = GetDC(Some(hwnd));
    let old = SelectObject(hdc, font.into());
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    let mut area = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    DrawTextW(
        hdc,
        &mut buf,
        &mut area,
        DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
    );
    SelectObject(hdc, old);
    let _ = ReleaseDC(Some(hwnd), hdc);
    (area.right - area.left, area.bottom - area.top)
}

/// 显示布局名标签：定位到显示器工作区的指定锚点，`duration` 毫秒后自动隐藏。
pub fn show(text: &str, monitor: &MonitorGeom, settings: &Settings) {
    if !settings.layout_name_label_enabled || text.is_empty() {
        return;
    }
    if !ensure_class() {
        return;
    }
    let Some(hwnd) = window() else {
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
    unsafe {
        let point_size = settings.layout_name_label_font_size as f32 * 72.0 / dpi as f32;
        let font = platform::font("Segoe UI", point_size, dpi, true);
        let (text_w, text_h) = measure(hwnd, font, text);
        let padding = settings.layout_name_label_padding;
        let width = (text_w + padding * 2).max(1);
        let height = (text_h + padding * 2).max(1);
        let (x, y) = anchor(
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
            TIMER_LABEL,
            settings.layout_name_label_duration.max(1) as u32,
            None,
        );
        let _ = DeleteObject(font.into());
    }
}

/// 隐藏标签（切换到别处或退出时调用）。
pub fn hide() {
    let raw = WINDOW.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(raw as *mut c_void);
        let _ = KillTimer(Some(hwnd), TIMER_LABEL);
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

unsafe extern "system" fn label_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER if wparam.0 == TIMER_LABEL => {
            let _ = KillTimer(Some(hwnd), TIMER_LABEL);
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let label = label_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let mut area = RECT::default();
    let _ = GetClientRect(hwnd, &mut area);
    let brush = CreateSolidBrush(label.background_color);
    FillRect(hdc, &area, brush);
    let _ = DeleteObject(brush.into());
    if !label.text.is_empty() {
        let dpi = label.dpi.max(96);
        let point_size = label.font_size as f32 * 72.0 / dpi as f32;
        let font = platform::font("Segoe UI", point_size, dpi, true);
        let old = SelectObject(hdc, font.into());
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, label.text_color);
        let mut buf: Vec<u16> = label.text.encode_utf16().collect();
        DrawTextW(
            hdc,
            &mut buf,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }
    let _ = EndPaint(hwnd, &ps);
}

#[cfg(test)]
mod tests {
    use super::anchor;

    fn work() -> windows::Win32::Foundation::RECT {
        windows::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        }
    }

    #[test]
    fn anchor_covers_nine_positions() {
        assert_eq!(anchor(0, &work(), 200, 50), (0, 0));
        assert_eq!(anchor(1, &work(), 200, 50), (860, 0));
        assert_eq!(anchor(2, &work(), 200, 50), (1720, 0));
        assert_eq!(anchor(4, &work(), 200, 50), (860, 515));
        assert_eq!(anchor(8, &work(), 200, 50), (1720, 1030));
    }

    #[test]
    fn anchor_clamps_out_of_range_placement() {
        assert_eq!(anchor(-5, &work(), 200, 50), (0, 0));
        assert_eq!(anchor(99, &work(), 200, 50), (1720, 1030));
    }
}
