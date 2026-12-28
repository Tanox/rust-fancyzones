//! 覆盖层绘制：色键背景、分区底色/边框/编号与点击穿透窗口过程。

use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::platform;

use super::payloads;

/// 抠透明用的色键（洋红，正常分区配色不会用到）。
pub(super) const KEY_COLOR: COLORREF = COLORREF(0x00FF_00FF);

/// 一次绘制需要的颜色与显示选项（窗口绘制与离屏探针共用）。
#[derive(Clone)]
pub(super) struct ZoneStyle {
    pub(super) zone_color: COLORREF,
    pub(super) border_color: COLORREF,
    pub(super) highlight_color: COLORREF,
    pub(super) number_color: COLORREF,
    pub(super) show_number: bool,
    pub(super) dpi: u32,
}

static CLASS_READY: AtomicBool = AtomicBool::new(false);

/// 注册覆盖层窗口类；注册失败时保持未就绪，下次调用可重试。
pub(super) fn ensure_class() -> bool {
    if CLASS_READY.load(Ordering::Acquire) {
        return true;
    }
    unsafe {
        let Ok(instance) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let name = platform::wide("FancyZones_ZonesOverlay");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(overlay_proc),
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

pub(super) unsafe extern "system" fn overlay_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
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
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    let key = CreateSolidBrush(KEY_COLOR);
    FillRect(hdc, &rect, key);
    let _ = DeleteObject(key.into());

    let payload = {
        let map = payloads().lock().unwrap_or_else(|e| e.into_inner());
        map.get(&(hwnd.0 as isize))
            .map(|p| (p.zones.clone(), p.highlighted.clone(), p.style.clone()))
    };
    if let Some((zones, highlighted, style)) = payload {
        paint_zones(hdc, &zones, &highlighted, &style);
    }
    let _ = EndPaint(hwnd, &ps);
}

/// 把分区底色/边框/编号画到任意 DC（窗口绘制与离屏像素探针共用同一段代码）。
pub(super) fn paint_zones(hdc: HDC, zones: &[RECT], highlighted: &[usize], style: &ZoneStyle) {
    let font = platform::font("Segoe UI", 20.0, style.dpi.max(96), true);
    unsafe {
        for (index, zone) in zones.iter().enumerate() {
            let active = highlighted.contains(&index);
            let brush = CreateSolidBrush(if active {
                style.highlight_color
            } else {
                style.zone_color
            });
            FillRect(hdc, zone, brush);
            let _ = DeleteObject(brush.into());
            let border = CreateSolidBrush(style.border_color);
            FrameRect(hdc, zone, border);
            let _ = DeleteObject(border.into());
            if style.show_number {
                let mut label: Vec<u16> = (index + 1).to_string().encode_utf16().collect();
                let mut area = *zone;
                let _ = SetBkMode(hdc, TRANSPARENT);
                let _ = SetTextColor(hdc, style.number_color);
                let old = SelectObject(hdc, font.into());
                DrawTextW(
                    hdc,
                    &mut label,
                    &mut area,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
                SelectObject(hdc, old);
            }
        }
        let _ = DeleteObject(font.into());
    }
}
