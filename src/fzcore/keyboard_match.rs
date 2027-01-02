//! 键盘热键判定：在低层钩子回调内做纯内存匹配（不读盘；仅吸附和弦命中时检查前景窗口）。
//!
//! 读取无锁 `state::hook_snapshot()` 快照，避免在钩子回调里等待主状态锁。

use crate::fzcore::settings::Settings;
use crate::fzcore::{drag, state, window};
use crate::hotkey::Hotkey;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::keyboard_state;
use super::{MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};

/// 前景窗口是否可被手动吸附（对齐上游 `ShouldProcessSnapHotkey` 的 `IsProcessableManually`）。
/// 不可处理（桌面/任务栏/被排除应用等）时不吞 `Win+方向键`，交还系统原生吸附。
pub(super) fn foreground_ready(settings: &Settings) -> bool {
    // SAFETY: 无入参，只读当前前台窗口句柄；返回 0 时按「不可处理」处理。
    let hwnd = unsafe { GetForegroundWindow() };
    !hwnd.0.is_null() && window::is_processable(hwnd, settings)
}

/// 修饰键位是否与热键设置完全一致（不检查主键）。
pub(super) fn mods_match(hk: &Hotkey, mods: u32) -> bool {
    hk.win == (mods & MOD_WIN != 0)
        && hk.ctrl == (mods & MOD_CTRL != 0)
        && hk.alt == (mods & MOD_ALT != 0)
        && hk.shift == (mods & MOD_SHIFT != 0)
}

pub(super) fn matches(hk: &Hotkey, vk: u32, mods: u32) -> bool {
    hk.code != 0 && hk.code as u32 == vk && mods_match(hk, mods)
}

/// 旋转和弦（对齐上游 `IsMonitorRotationChordDown`）：`monitorRotation` 开、
/// 修饰键集合与 `monitorRotation_hotkey` 完全一致，且热键主键处于按下态。
pub(crate) fn rotation_chord_down(settings: &crate::fzcore::settings::Settings, mods: u32) -> bool {
    let hk = &settings.monitor_rotation_hotkey;
    settings.monitor_rotation
        && hk.code != 0
        && mods_match(hk, mods)
        && keyboard_state::is_down(hk.code as u32)
}

/// 旋转和弦激活期间：左右方向键触发旋转，激活键本身也要吞掉。
fn rotation_swallow(
    settings: &crate::fzcore::settings::Settings,
    vk: u32,
    mods: u32,
) -> Option<bool> {
    if !rotation_chord_down(settings, mods) {
        return None;
    }
    let code = settings.monitor_rotation_hotkey.code as u32;
    (vk == 0x25 || vk == 0x27 || vk == code).then_some(true)
}

/// 主键盘/小键盘数字键映射为 0–9（与 PowerToys `layout-hotkeys.json` 的 `key` 口径一致）。
pub(super) fn quick_digit(vk: u32) -> Option<i32> {
    match vk {
        0x30..=0x39 => Some((vk - 0x30) as i32),
        0x60..=0x69 => Some((vk - 0x60) as i32),
        _ => None,
    }
}

pub(super) fn is_quick_layout(vk: u32, mods: u32, dragging: bool) -> bool {
    let chord = mods & (MOD_WIN | MOD_CTRL | MOD_ALT) == MOD_WIN | MOD_CTRL | MOD_ALT;
    // 对齐上游：非拖拽时要求松开 Shift，拖拽中不限制 Shift
    (chord && (dragging || (mods & MOD_SHIFT) == 0)) && quick_digit(vk).is_some()
}

pub(super) fn is_snap_chord(vk: u32, mods: u32, move_based_on_position: bool) -> bool {
    let win = mods & MOD_WIN != 0;
    let ctrl = mods & MOD_CTRL != 0;
    let alt = mods & MOD_ALT != 0;
    let shift = mods & MOD_SHIFT != 0;
    win && ((!shift && !ctrl) || (ctrl && alt))
        && matches!(vk, 0x25..=0x28)
        && (vk == 0x25 || vk == 0x27 || move_based_on_position)
}

/// 钩子回调内的纯内存判定（不读盘、不执行窗口操作）。
/// 返回 `swallow = true` 表示需要吞掉按键，阻止系统继续处理（如 `Win+方向键`）。
/// `snap_ready` 仅在命中吸附和弦时调用，返回 false 则既不吞键也不投递（交还系统处理）。
pub(super) fn classify(
    vk: u32,
    mods: u32,
    snap_ready: impl FnOnce(&Settings) -> bool,
) -> Option<bool> {
    // 读取无锁快照，避免在低层钩子回调里等待主状态锁或深拷贝
    let snap = state::hook_snapshot();
    let settings = &snap.settings;
    let hotkeys = &snap.layout_hotkeys;
    // 旋转和弦优先于其它热键（与上游 OnKeyDown 顺序一致）
    if let Some(swallow) = rotation_swallow(settings, vk, mods) {
        return Some(swallow);
    }
    if matches(&settings.editor_hotkey, vk, mods) {
        return Some(false);
    }
    if settings.window_switching
        && !drag::is_active()
        && (matches(&settings.next_tab_hotkey, vk, mods)
            || matches(&settings.prev_tab_hotkey, vk, mods))
    {
        return Some(true);
    }
    if settings.quick_layout_switch && is_quick_layout(vk, mods, drag::is_active()) {
        let digit = quick_digit(vk).unwrap_or(-1);
        if hotkeys.iter().any(|(key, _)| *key == digit) {
            return Some(true);
        }
    }
    if settings.override_snap_hotkeys
        && !drag::is_active()
        && is_snap_chord(vk, mods, settings.move_windows_based_on_position)
        && snap_ready(settings)
    {
        return Some(true);
    }
    None
}
