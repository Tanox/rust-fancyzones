//! 拖拽吸附会话状态与覆盖层显示辅助。

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorInfo, LoadCursorW, CURSORINFO, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE,
};

use crate::fzcore::applied::find_for_monitor;
use crate::fzcore::monitor::{self, MonitorGeom};
use crate::fzcore::overlay;
use crate::fzcore::settings::Settings;
use crate::fzcore::state;
use crate::fzcore::window;
use crate::fzcore::zones::{self, PixelZone};

pub(super) struct DragSession {
    pub(super) hwnd: isize,
    pub(super) settings: Settings,
    pub(super) monitor: isize,
    pub(super) zones: Vec<PixelZone>,
    pub(super) sensitivity: i32,
    pub(super) algorithm: i32,
    pub(super) snapping: bool,
    pub(super) highlighted: Vec<usize>,
    pub(super) had_saved: bool,
    /// 副鼠标键（右键/X 键或中键）切换吸附的开关状态
    pub(super) secondary: bool,
    /// 中键多选状态（仅 `mouse_middle_click_spanning_multiple_zones` 开启时使用）
    pub(super) middle: bool,
    /// 多选起点的分区命中，用于合并区间
    pub(super) initial_highlight: Vec<usize>,
    /// 滚轮切换布局的候选 uuid 列表（拖拽开始时计算）
    pub(super) cycle_ids: Vec<String>,
    /// 拖拽开始时的窗口特征（用于识别合并回原窗口的 Chromium 标签页）
    pub(super) tabs: super::drag_tabs::TabState,
}

/// 本体未提权时拦截提权窗口的拖拽：命中则提示一次并返回 true，调用方应放弃本次拖拽
/// （对齐上游 `WindowDrag` / `WindowMouseSnap` 的 `!is_process_elevated() && IsProcessOfWindowElevated()`）。
pub(super) fn blocked_by_elevation(hwnd: HWND) -> bool {
    if !crate::fzcore::elevation::should_block_drag(hwnd) {
        return false;
    }
    crate::fzcore::elevation::warn_once();
    true
}

/// 当前光标是否为缩放窗口用的尺寸光标（对齐上游 `IsCursorTypeIndicatingSizeEvent`：
/// `GetCursorInfo` 后与四种 `IDC_SIZE*` 光标句柄比对；读取失败按非尺寸光标处理）。
pub(super) fn cursor_is_size() -> bool {
    let mut info = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetCursorInfo(&mut info) }.is_err() {
        return false;
    }
    let ids = [IDC_SIZENS, IDC_SIZEWE, IDC_SIZENESW, IDC_SIZENWSE]
        .map(|id| unsafe { LoadCursorW(None, id) }.map_or(0, |c| c.0 as isize));
    is_size_cursor_handle(info.hCursor.0 as isize, ids)
}

/// 纯判定：光标句柄是否命中四种尺寸光标（句柄为 0 表示无效/未加载）。
fn is_size_cursor_handle(hcursor: isize, ids: [isize; 4]) -> bool {
    hcursor != 0 && ids.contains(&hcursor)
}

/// 拖拽入口过滤：覆盖层窗口、不可处理窗口、提权窗口与尺寸光标（拖边框缩放）都放弃本次拖拽
/// （对齐上游 `WindowDrag::Create` 的入口判定）。
pub(super) fn can_start(hwnd: HWND, settings: &Settings) -> bool {
    !window::is_overlay(hwnd)
        && window::is_processable(hwnd, settings)
        && !blocked_by_elevation(hwnd)
        && !cursor_is_size()
}

/// 吸附开关：Shift 与副鼠标键状态按异或决定（对齐上游 `DraggingState::UpdateDraggingState`）。
pub(super) fn snapping_state(shift_drag: bool, shift: bool, secondary: bool) -> bool {
    if shift_drag {
        shift ^ secondary
    } else {
        !(shift ^ secondary)
    }
}

pub(super) fn hwnd_of(raw: isize) -> HWND {
    HWND(raw as *mut std::ffi::c_void)
}

pub(super) fn zones_for(monitor: &MonitorGeom) -> (Vec<PixelZone>, i32) {
    let layout = state::with(|s| find_for_monitor(&s.applied, monitor));
    let zones = zones::zones_for(monitor, &layout);
    (zones, layout.sensitivity_radius)
}

/// 设置快照字段：`(show_zones_on_all_monitors, make_transparent, restore_size, shift_drag)`。
pub(super) fn flags(settings: &Settings) -> (bool, bool, bool, bool) {
    (
        settings.show_zones_on_all_monitors,
        settings.make_dragged_window_transparent,
        settings.restore_size,
        settings.shift_drag,
    )
}

pub(super) fn overlay_algorithm() -> i32 {
    state::with(|s| s.settings.overlapping_algorithm)
}

pub(super) fn show_overlays(session: &DragSession, monitor: &MonitorGeom) {
    show_overlays_data(
        monitor,
        &session.zones,
        &session.highlighted,
        &session.settings,
    );
}

/// 用独立数据刷新覆盖层，供调用方在释放拖拽锁后执行 GDI/枚举操作。
pub(super) fn show_overlays_data(
    monitor: &MonitorGeom,
    zones: &[PixelZone],
    highlighted: &[usize],
    settings: &Settings,
) {
    let (all, _, _, _) = flags(settings);
    // 跨显示器分区只有一个合成工作区，其它显示器不再单独画覆盖层
    if all && !crate::fzcore::viewport::enabled() {
        for m in monitor::all() {
            if m.handle == monitor.handle {
                overlay::show_for(&m, zones, highlighted, settings);
            } else {
                let (z, _) = zones_for(&m);
                overlay::show_for(&m, &z, &[], settings);
            }
        }
    } else {
        overlay::show_for(monitor, zones, highlighted, settings);
    }
}

pub(super) fn enter_snapping(session: &mut DragSession, hwnd: HWND, monitor: &MonitorGeom) {
    session.snapping = true;
    session.highlighted.clear();
    let (_, transparent, _, _) = flags(&session.settings);
    if transparent {
        window::set_drag_transparency(hwnd, true);
    }
    show_overlays(session, monitor);
}

pub(super) fn leave_snapping(session: &mut DragSession, hwnd: HWND) {
    session.snapping = false;
    session.highlighted.clear();
    window::set_drag_transparency(hwnd, false);
    overlay::hide_all();
}

/// 若当前拖拽会话属于该窗口则清除，返回是否清除了会话。
pub(super) fn clear_session(hwnd_raw: isize) -> bool {
    let mut guard = super::drag().lock().unwrap_or_else(|e| e.into_inner());
    let matched = matches!(guard.as_ref(), Some(s) if s.hwnd == hwnd_raw);
    if matched {
        *guard = None;
    }
    matched
}

/// 无条件清空拖拽会话。
pub(super) fn reset_session() {
    *super::drag().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod tests {
    use super::is_size_cursor_handle;

    #[test]
    fn size_cursor_matches_the_four_handles() {
        let ids = [11, 22, 33, 44];
        for id in ids {
            assert!(is_size_cursor_handle(id, ids));
        }
        assert!(!is_size_cursor_handle(99, ids));
        // 句柄为 0（未加载/读取失败）一律不算尺寸光标
        assert!(!is_size_cursor_handle(0, [0, 0, 0, 0]));
    }
}
