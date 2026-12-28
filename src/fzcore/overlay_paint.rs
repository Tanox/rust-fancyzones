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
        map.get(&(hwnd.0 as isize)).map(|p| {
            (
                p.zones.clone(),
                p.highlighted.clone(),
                p.zone_color,
                p.border_color,
                p.highlight_color,
                p.number_color,
                p.show_number,
                p.dpi,
            )
        })
    };
    if let Some((
        zones,
        highlighted,
        zone_color,
        border_color,
        highlight_color,
        number_color,
        show_number,
        dpi,
    )) = payload
    {
        let font = platform::font("Segoe UI", 20.0, dpi.max(96), true);
        for (index, zone) in zones.iter().enumerate() {
            let active = highlighted.contains(&index);
            let brush = CreateSolidBrush(if active { highlight_color } else { zone_color });
            FillRect(hdc, zone, brush);
            let _ = DeleteObject(brush.into());
            let border = CreateSolidBrush(border_color);
            FrameRect(hdc, zone, border);
            let _ = DeleteObject(border.into());
            if show_number {
                let mut label: Vec<u16> = (index + 1).to_string().encode_utf16().collect();
                let mut area = *zone;
                let _ = SetBkMode(hdc, TRANSPARENT);
                let _ = SetTextColor(hdc, number_color);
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
    let _ = EndPaint(hwnd, &ps);
}
