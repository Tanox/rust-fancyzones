//! 全透明「编码光标」的创建（仅 `CreateIconIndirect` 一枚独立句柄）：
//! 颜色位图全 0（alpha 0）+ AND 掩码全 1 → 完全不可见；热点 `x = 槽位号、y = 0` 用于隐藏期间识别形状。
//! 每个槽位必须各自创建独立句柄（不能共用同一个 HCURSOR，因为 `SetSystemCursor` 成功会销毁传入句柄）。

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::BOOL;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, RGBQUAD,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HCURSOR, ICONINFO};

use super::cursor_ids::encode_slot;

/// 透明替身光标的边长（像素）：各系统光标统一换成这个尺寸，热点编码与尺寸无关。
const CURSOR_SIZE: i32 = 32;
/// 单色 AND 掩码字节数（`CURSOR_SIZE × CURSOR_SIZE / 8`）。
const MASK_BYTES: usize = (CURSOR_SIZE * CURSOR_SIZE / 8) as usize;

/// 造一枚全透明光标的独立 HCURSOR：`CreateIconIndirect` 会复制位图，局部位图随即释放。
/// 返回的句柄交给 `SetSystemCursor`（成功即由系统销毁）或调用方 `DestroyIcon`。
pub(super) fn transparent_icon(slot: usize) -> Option<HCURSOR> {
    // SAFETY: 位图与图标句柄都在本函数内创建并即时释放——`bits` 缓冲只按 `CURSOR_SIZE² × 4`
    // 写入清零，`CreateIconIndirect` 会复制两张位图，随后两张位图各自 `DeleteObject`；
    // 返回的 `HCURSOR` 所有权交给调用方（`SetSystemCursor` 或 `DestroyIcon`）。
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: CURSOR_SIZE,
                biHeight: -CURSOR_SIZE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            bmiColors: [RGBQUAD::default()],
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let color = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(color.into());
            return None;
        }
        // 颜色位图必须全透明：显式清零，不依赖新 DIB 的初始内容
        std::ptr::write_bytes(bits as *mut u8, 0, (CURSOR_SIZE * CURSOR_SIZE * 4) as usize);
        let mask_bits = [0xFFu8; MASK_BYTES];
        let mask = CreateBitmap(
            CURSOR_SIZE,
            CURSOR_SIZE,
            1,
            1,
            Some(mask_bits.as_ptr() as *const c_void),
        );
        let (hx, hy) = encode_slot(slot);
        let icon_info = ICONINFO {
            fIcon: BOOL(0),
            xHotspot: hx,
            yHotspot: hy,
            hbmMask: mask,
            hbmColor: color,
        };
        let icon = CreateIconIndirect(&icon_info).ok();
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        icon.map(|handle| HCURSOR(handle.0))
    }
}
