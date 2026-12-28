use std::sync::Mutex;

use crate::fzcore::settings::Settings;
use crate::hotkey::Hotkey;

use super::state;
use super::{classify, MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};

// 这些测试共享全局 CoreState，必须串行避免相互覆盖设置
static TEST_LOCK: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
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
    assert_eq!(classify(0x41, MOD_WIN), None);
    assert_eq!(classify(0x25, 0), None);
}

#[test]
fn classify_swallows_snap_chord_only() {
    let _guard = lock();
    reset_state(|s, _| s.override_snap_hotkeys = true);
    assert_eq!(classify(0x25, MOD_WIN), Some(true));
    assert_eq!(classify(0x25, MOD_WIN | MOD_CTRL | MOD_ALT), Some(true));
    assert_eq!(classify(0x26, MOD_WIN | MOD_ALT), None);
    assert_eq!(classify(0x26, MOD_WIN | MOD_SHIFT), None);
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
    assert_eq!(classify(0xC0, MOD_WIN | MOD_SHIFT), Some(false));
    assert_eq!(classify(0xC0, MOD_WIN), None);
}

#[test]
fn classify_quick_layout_requires_registered_digit() {
    let _guard = lock();
    reset_state(|_, hotkeys| hotkeys.push((1, "layout-uuid".into())));
    assert_eq!(classify(0x31, MOD_WIN | MOD_CTRL | MOD_ALT), Some(true));
    // 小键盘数字键与主键盘数字键等效
    assert_eq!(classify(0x61, MOD_WIN | MOD_CTRL | MOD_ALT), Some(true));
    assert_eq!(classify(0x32, MOD_WIN | MOD_CTRL | MOD_ALT), None);
    assert_eq!(classify(0x31, 0), None);
}
