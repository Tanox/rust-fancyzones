use crate::hotkey::Hotkey;

use super::state;
use super::{classify, MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};
use crate::fzcore::settings::Settings;

fn reset_state(edit: impl FnOnce(&mut Settings, &mut Vec<(i32, String)>)) {
    state::with(|s| {
        s.settings = Settings::default();
        s.layout_hotkeys.clear();
        edit(&mut s.settings, &mut s.layout_hotkeys);
    });
}

#[test]
fn classify_ignores_unrelated_keys() {
    reset_state(|s, _| s.override_snap_hotkeys = true);
    assert_eq!(classify(0x41, MOD_WIN), None);
    assert_eq!(classify(0x25, 0), None);
}

#[test]
fn classify_swallows_snap_chord_only() {
    reset_state(|s, _| s.override_snap_hotkeys = true);
    assert_eq!(classify(0x25, MOD_WIN), Some(true));
    assert_eq!(classify(0x25, MOD_WIN | MOD_CTRL | MOD_ALT), Some(true));
    assert_eq!(classify(0x26, MOD_WIN | MOD_ALT), None);
    assert_eq!(classify(0x26, MOD_WIN | MOD_SHIFT), None);
}

#[test]
fn classify_editor_hotkey_passes_through() {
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
    reset_state(|_, hotkeys| hotkeys.push((1, "layout-uuid".into())));
    assert_eq!(classify(0x31, MOD_WIN | MOD_CTRL | MOD_ALT), Some(true));
    assert_eq!(classify(0x32, MOD_WIN | MOD_CTRL | MOD_ALT), None);
    assert_eq!(classify(0x31, 0), None);
}
