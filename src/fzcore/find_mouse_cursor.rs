//! 系统光标的隐藏/恢复与形状识别（Win32 侧）：
//! 动画开始时把 16 个系统标准光标逐个替换成全透明「编码光标」（热点 x = 槽位号），
//! 结束、关闭开关或进程退出时用 `SystemParametersInfoW(SPI_SETCURSORS)` 还原用户光标方案；
//! 隐藏期间读回当前光标热点即可识别系统正在用哪种光标形状。

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetCursorInfo, GetCursorPos, GetIconInfo, SetSystemCursor, SystemParametersInfoW,
    CURSORINFO, CURSOR_SHOWING, CURSOR_SUPPRESSED, HICON, ICONINFO, SPIF_SENDCHANGE,
    SPI_SETCURSORS, SYSTEM_CURSOR_ID,
};

use super::cursor_icon::transparent_icon;
use super::cursor_ids::{decode_slot, should_hide, CURSOR_IDS};
use super::icon::Sources;

/// 进程内是否已做过「自愈恢复」（只做一次，避免每次热加载都重载光标方案）。
static HEALED: AtomicBool = AtomicBool::new(false);

/// 隐藏系统光标的 RAII 守卫：`Drop` 时还原用户光标方案（结束、关闭开关、进程退出都走它）。
pub(super) struct Hidden {
    active: bool,
}

impl Hidden {
    /// 未安装（光标未隐藏/不应隐藏）的空守卫。
    pub(super) fn inactive() -> Hidden {
        Hidden { active: false }
    }

    /// 逐个把 16 个系统标准光标替换成全透明编码光标；全部失败视为未隐藏。
    /// 光标本就不显示或被系统抑制（触摸/无指针输入）时不做替换。
    pub(super) fn install() -> Hidden {
        let Some(state) = cursor_state() else {
            return Hidden::inactive();
        };
        if !should_hide(state.showing, state.suppressed) {
            return Hidden::inactive();
        }
        let mut installed = 0usize;
        for (slot, id) in CURSOR_IDS.iter().enumerate() {
            let Some(icon) = transparent_icon(slot) else {
                continue;
            };
            // SAFETY: icon 由 transparent_icon 新建；成功即把所有权交给系统（还原时由系统销毁），失败则下面自行销毁。
            if unsafe { SetSystemCursor(icon, SYSTEM_CURSOR_ID(*id)) }.is_ok() {
                // 成功时系统接管句柄并在还原时销毁
                installed += 1;
            } else {
                // 失败（如部分系统不接受 OCR_SIZE）：句柄未交给系统，自行销毁
                // SAFETY: 与成功路径互斥——句柄没有交给系统，只能在这里销毁，且只销毁一次。
                unsafe {
                    let _ = DestroyIcon(HICON(icon.0));
                }
            }
        }
        Hidden {
            active: installed > 0,
        }
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        if self.active {
            restore();
        }
    }
}

/// 还原用户光标方案（含 .ani 动画方案）：系统按注册表里的光标设置重新加载。
pub(super) fn restore() {
    // SAFETY: 只让系统按注册表里的光标设置重载方案，不传缓冲区，失败也无需清理。
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE);
    }
}

/// 自愈恢复：上次进程异常退出可能把系统光标留成全透明，本进程首次装钩子时还原一次。
pub(super) fn self_heal() {
    if !HEALED.swap(true, Ordering::AcqRel) {
        restore();
    }
}

/// 当前系统光标的可见状态快照。
struct CursorState {
    raw: isize,
    showing: bool,
    suppressed: bool,
}

fn cursor_state() -> Option<CursorState> {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: info 是栈上结构且 cbSize 已按自身大小填好，API 只写这一个结构。
    unsafe {
        GetCursorInfo(&mut info).ok()?;
    }
    let flags = info.flags.0;
    Some(CursorState {
        raw: info.hCursor.0 as isize,
        showing: (flags & CURSOR_SHOWING.0) != 0,
        suppressed: (flags & CURSOR_SUPPRESSED.0) != 0,
    })
}

/// 识别当前活动光标对应的槽位：先按预加载句柄匹配（尚未隐藏时），
/// 隐藏后读热点 `x` 反解槽位；应用私有光标（句柄不匹配且热点不合法）返回 `None`。
pub(super) fn active_slot(sources: &Sources) -> Option<usize> {
    let state = cursor_state()?;
    if state.raw == 0 || !state.showing {
        return None;
    }
    if let Some(slot) = sources.slot_of_handle(state.raw) {
        return Some(slot);
    }
    let (hx, hy) = hotspot_of(state.raw)?;
    decode_slot(hx, hy)
}

/// 读句柄当前的热点（`GetIconInfo` 返回的两张位图用完立即释放，避免 GDI 句柄泄漏）。
fn hotspot_of(raw: isize) -> Option<(u32, u32)> {
    // SAFETY: raw 是 GetCursorInfo 读到的活动光标句柄（调用方已确认可见、非 0）；
    // GetIconInfo 给出的两张位图在返回前 DeleteObject，不留 GDI 泄漏。
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(HICON(raw as *mut c_void), &mut info).ok()?;
        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(info.hbmColor.into());
        }
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(info.hbmMask.into());
        }
        Some((info.xHotspot, info.yHotspot))
    }
}

/// 读取光标屏幕坐标（虚拟屏坐标，副显示器上可能为负）。
pub(super) fn cursor_pos() -> Option<POINT> {
    let mut pt = POINT::default();
    // SAFETY: pt 是栈上 POINT，API 只写坐标。
    unsafe { GetCursorPos(&mut pt).is_ok().then_some(pt) }
}

/// 光标当前所在显示器的 DPI（下限 96）：用于校准晃动位移阈值与覆盖层留白。
pub(super) fn cursor_dpi() -> Option<u32> {
    cursor_pos().map(dpi_at)
}

/// 按光标位置取显示器 DPI（取不到或低于 96 时回落 96，避免阈值恒为 0）。
pub(super) fn dpi_at(pt: POINT) -> u32 {
    super::super::monitor::of_point(pt)
        .map(|m| m.dpi)
        .unwrap_or(96)
        .max(96)
}
