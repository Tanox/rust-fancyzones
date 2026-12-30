use std::sync::Mutex;

use crate::fzcore::settings::Settings;
use crate::hotkey::Hotkey;

use super::state;
use super::{classify, keyboard_state, MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};

// 这些测试共享全局 CoreState 与按键位图，必须串行避免相互覆盖设置
static TEST_LOCK: Mutex<()> = Mutex::new(());

pub(super) fn lock() -> std::sync::MutexGuard<'static, ()> {
    let guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    keyboard_state::reset();
    guard
}

fn reset_state(edit: impl FnOnce(&mut Settings, &mut Vec<(i32, String)>)) {
    state::with(|s| {
        s.settings = Settings::default();
        s.layout_hotkeys.clear();
        edit(&mut s.settings, &mut s.layout_hotkeys);
    });
    state::refresh_hook_snapshot();
}

#[test]
fn classify_ignores_unrelated_keys() {
    let _guard = lock();
    reset_state(|s, _| s.override_snap_hotkeys = true);
    assert_eq!(classify(0x41, MOD_WIN, |_| true), None);
    assert_eq!(classify(0x25, 0, |_| true), None);
}

#[test]
fn classify_swallows_snap_chord_only() {
    let _guard = lock();
    reset_state(|s, _| s.override_snap_hotkeys = true);
    assert_eq!(classify(0x25, MOD_WIN, |_| true), Some(true));
    assert_eq!(
        classify(0x25, MOD_WIN | MOD_CTRL | MOD_ALT, |_| true),
        Some(true)
    );
    assert_eq!(classify(0x26, MOD_WIN | MOD_ALT, |_| true), None);
    assert_eq!(classify(0x26, MOD_WIN | MOD_SHIFT, |_| true), None);
}

#[test]
fn classify_snap_chord_requires_processable_foreground() {
    let _guard = lock();
    reset_state(|s, hotkeys| {
        s.override_snap_hotkeys = true;
        hotkeys.push((1, "layout-uuid".into()));
    });
    // 前景窗口不可处理（桌面/任务栏/排除应用）时不吞键，交还系统原生吸附
    assert_eq!(classify(0x25, MOD_WIN, |_| false), None);
    assert_eq!(classify(0x26, MOD_WIN, |_| false), None);
    // 其它热键的吞键判定不受前景窗口影响
    assert_eq!(
        classify(0x31, MOD_WIN | MOD_CTRL | MOD_ALT, |_| false),
        Some(true)
    );
    // 可处理时照常吞键
    assert_eq!(classify(0x25, MOD_WIN, |_| true), Some(true));
}

#[test]
fn classify_editor_hotkey_passes_through() {
    let _guard = lock();
    reset_state(|s, _| {
        s.editor_hotkey = Hotkey {
            win: true,
            shift: true,
            code: 0xC0,
            ..Default::default()
        };
    });
    assert_eq!(classify(0xC0, MOD_WIN | MOD_SHIFT, |_| true), Some(false));
    assert_eq!(classify(0xC0, MOD_WIN, |_| true), None);
}

#[test]
fn classify_quick_layout_requires_registered_digit() {
    let _guard = lock();
    reset_state(|_, hotkeys| hotkeys.push((1, "layout-uuid".into())));
    assert_eq!(
        classify(0x31, MOD_WIN | MOD_CTRL | MOD_ALT, |_| true),
        Some(true)
    );
    // 小键盘数字键与主键盘数字键等效
    assert_eq!(
        classify(0x61, MOD_WIN | MOD_CTRL | MOD_ALT, |_| true),
        Some(true)
    );
    assert_eq!(classify(0x32, MOD_WIN | MOD_CTRL | MOD_ALT, |_| true), None);
    assert_eq!(classify(0x31, 0, |_| true), None);
    // 非拖拽时按住 Shift 不触发快速切换（对齐上游 changeLayoutWhileNotDragging）
    assert_eq!(
        classify(0x31, MOD_WIN | MOD_CTRL | MOD_ALT | MOD_SHIFT, |_| true),
        None
    );
}

#[test]
fn classify_rotation_chord_swallows_activator_and_arrows() {
    let _guard = lock();
    reset_state(|s, _| s.monitor_rotation = true);
    // 按住 Alt 与激活键 X（默认 Alt+X）
    keyboard_state::press(0xA4);
    keyboard_state::press(0x58);
    assert_eq!(classify(0x58, MOD_ALT, |_| true), Some(true));
    assert_eq!(classify(0x25, MOD_ALT, |_| true), Some(true));
    assert_eq!(classify(0x27, MOD_ALT, |_| true), Some(true));
    // 和弦期间其它键不吞
    assert_eq!(classify(0x41, MOD_ALT, |_| true), None);
    // 多按一个修饰键后和弦不成立（退化为普通键）
    keyboard_state::press(0xA0);
    assert_eq!(classify(0x25, MOD_ALT | MOD_SHIFT, |_| true), None);
    keyboard_state::release(0xA0);
    keyboard_state::release(0x58);
    keyboard_state::release(0xA4);
    // 激活键松开后方向键不再被旋转和弦吞掉
    assert_eq!(classify(0x25, MOD_ALT, |_| true), None);
}

#[test]
fn classify_rotation_requires_setting() {
    let _guard = lock();
    reset_state(|s, _| s.monitor_rotation = false);
    keyboard_state::press(0xA4);
    keyboard_state::press(0x58);
    assert_eq!(classify(0x25, MOD_ALT, |_| true), None);
    assert_eq!(classify(0x58, MOD_ALT, |_| true), None);
    keyboard_state::release(0x58);
    keyboard_state::release(0xA4);
}
