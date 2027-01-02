//! 托盘图标与窗口图标：优先使用 exe 内嵌图标资源，失败时回退程序化绘制（深色圆角底 + 蓝色分区条）。

use std::ffi::c_void;
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

const BG: [u8; 3] = [32, 32, 32];
const FG: [u8; 3] = [0, 120, 215];

/// 从 exe 内嵌图标资源（图标组 ID 1，由 build.rs 从 assets/app.ico 生成）加载指定尺寸。
pub fn app_icon(size: i32) -> HICON {
    let size = size.max(16);
    // SAFETY: 取本进程 exe 模块句柄（`null` 宽指针即当前进程），由系统持有、不需释放。
    let module = unsafe { GetModuleHandleW(PCWSTR::null()) };
    let Ok(module) = module else {
        return HICON::default();
    };
    // SAFETY: 资源名用的是 `MAKEINTRESOURCEW(1)` 约定（低地址整数当指针，系统不解引用）；
    // 实例句柄来自上一句 `GetModuleHandleW`。返回的 HICON 由调用方按系统图标语义持有。
    unsafe {
        match LoadImageW(
            Some(HINSTANCE(module.0)),
            // MAKEINTRESOURCEW(1)：低地址整数常量指针（值为 1，不可解引用）
            PCWSTR(std::ptr::without_provenance::<u16>(1)),
            IMAGE_ICON,
            size,
            size,
            LR_DEFAULTCOLOR,
        ) {
            Ok(handle) => HICON(handle.0),
            Err(_) => HICON::default(),
        }
    }
}

/// 通知区图标：优先使用 exe 内嵌图标资源（按系统小图标尺寸加载），失败时回退程序化绘制。
pub fn tray_icon_preferred(size: i32) -> HICON {
    let embedded = app_icon(size);
    if embedded.0.is_null() {
        tray_icon(size)
    } else {
        embedded
    }
}

pub fn tray_icon(size: i32) -> HICON {
    let size = size.max(16);
    let scale = size as f32 / 32.0;
    let mut pixels = vec![0u32; (size * size) as usize];

    for y in 0..size {
        for x in 0..size {
            let mut cover = 0.0f32;
            let mut color = [0u8; 3];
            const SUB: i32 = 4;
            for sy in 0..SUB {
                for sx in 0..SUB {
                    // 逻辑坐标回到 32×32 的设计网格
                    let lx = (x as f32 + (sx as f32 + 0.5) / SUB as f32) / scale;
                    let ly = (y as f32 + (sy as f32 + 0.5) / SUB as f32) / scale;

                    if in_bars(lx, ly) {
                        cover += 1.0;
                        color = FG;
                    } else if in_round_rect(lx, ly) {
                        cover += 1.0;
                        color = BG;
                    }
                }
            }

            let samples = (SUB * SUB) as f32;
            let alpha = (cover / samples * 255.0).round() as u32;
            let index = (y * size + x) as usize;
            pixels[index] = (alpha << 24)
                | ((color[2] as u32) << 16)
                | ((color[1] as u32) << 8)
                | color[0] as u32;
        }
    }

    // SAFETY: `pixels` 是上面刚按 `size × size` 生成的 RGBA 缓冲，长度与尺寸一致；
    // 生成出的 HICON 归调用方（失败返回空句柄）。
    unsafe { build_hicon(size, &pixels) }
}

fn in_bars(x: f32, y: f32) -> bool {
    (6.0..=14.0).contains(&x) && (6.0..=26.0).contains(&y)
        || (17.0..=26.0).contains(&x) && (6.0..=15.0).contains(&y)
        || (17.0..=26.0).contains(&x) && (18.0..=26.0).contains(&y)
}

/// 1..31 的 6px 圆角矩形
fn in_round_rect(x: f32, y: f32) -> bool {
    const LEFT: f32 = 1.0;
    const TOP: f32 = 1.0;
    const RIGHT: f32 = 31.0;
    const BOTTOM: f32 = 31.0;
    const RADIUS: f32 = 6.0;

    if x < LEFT || x > RIGHT || y < TOP || y > BOTTOM {
        return false;
    }
    let cx = x.clamp(LEFT + RADIUS, RIGHT - RADIUS);
    let cy = y.clamp(TOP + RADIUS, BOTTOM - RADIUS);
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= RADIUS * RADIUS
}

/// # Safety
///
/// `pixels` 必须恰好是 `size × size` 个像素（本文件只有 `render` 一处调用方，
/// 由它保证长度）；返回的 `HICON` 由调用方负责 `DestroyIcon`。
unsafe fn build_hicon(size: i32, pixels: &[u32]) -> windows::Win32::UI::WindowsAndMessaging::HICON {
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = size;
    bmi.bmiHeader.biHeight = -size;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB.0;

    let mut bits: *mut c_void = std::ptr::null_mut();
    let screen = GetDC(None);
    let color = CreateDIBSection(Some(screen), &bmi, DIB_RGB_COLORS, &mut bits, None, 0);
    ReleaseDC(None, screen);
    let Ok(color) = color else {
        return windows::Win32::UI::WindowsAndMessaging::HICON::default();
    };

    if !bits.is_null() {
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());
    }

    // 单色掩码全零：alpha 通道已决定透明区域（未初始化的位图可能残留垃圾位导致边缘杂点）
    let stride = ((size + 31) / 32 * 4) as usize;
    let zero_mask = vec![0u8; stride * size as usize];
    let mask = CreateBitmap(
        size,
        size,
        1,
        1,
        Some(zero_mask.as_ptr() as *const std::ffi::c_void),
    );
    let info = ICONINFO {
        fIcon: BOOL(1),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    let icon = CreateIconIndirect(&info).unwrap_or_default();

    let _ = DeleteObject(HGDIOBJ(color.0));
    let _ = DeleteObject(HGDIOBJ(mask.0));
    icon
}
