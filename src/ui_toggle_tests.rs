//! `ui_toggle` 的纯逻辑单测：开关轨道/滑块几何、配色与说明词条反查。

use super::keys::{desc_key, toggle_setting};
use super::*;
use crate::ui::{
    APPEARANCE, DRAG, ID_AUTOSTART_TOGGLE, ID_TOGGLE_BASE, LABEL_TOGGLE, MISC_TOGGLES, SWITCH,
    WINDOW_BEHAVIOR,
};

/// 96dpi 与 144dpi 两种行高下，轨道与滑块都不越界、不重叠、不为空。
#[test]
fn switch_track_fits_row_and_knob_fits_track() {
    for row_h in [TOGGLE_H, TOGGLE_H * 3 / 2] {
        for on in [false, true] {
            let row = rect(0, 0, 283, row_h);
            let (track, knob) = switch_track(row, on);
            assert!(
                track.left >= row.left && track.right <= row.right,
                "{track:?}"
            );
            assert!(
                track.top >= row.top && track.bottom <= row.bottom,
                "{track:?}"
            );
            assert!(
                knob.left >= track.left && knob.right <= track.right,
                "{knob:?}"
            );
            assert!(
                knob.top >= track.top && knob.bottom <= track.bottom,
                "{knob:?}"
            );
            assert!(
                knob.right > knob.left && knob.bottom > knob.top,
                "滑块不能为空"
            );
        }
    }
}

#[test]
fn knob_sits_left_when_off_and_right_when_on() {
    let row = rect(0, 0, 283, TOGGLE_H);
    let (off_track, off_knob) = switch_track(row, false);
    let (on_track, on_knob) = switch_track(row, true);
    assert_eq!(off_track, on_track);
    assert_eq!(off_knob.left, off_track.left + KNOB_INSET);
    assert_eq!(on_knob.right, on_track.right - KNOB_INSET);
    assert!(on_knob.left > off_knob.left);
    assert_ne!(switch_colors(true), switch_colors(false));
}

/// 每个开关控件都能反查到行内说明，且创建顺序与 `Form::build` 一致。
#[test]
fn every_toggle_control_resolves_its_description() {
    let mut count = 0;
    while let Some(key) = toggle_setting(count) {
        assert!(!key.is_empty());
        let id = i32::try_from(ID_TOGGLE_BASE + count).unwrap_or(0);
        assert!(desc_key(id).is_some(), "第 {count} 个开关缺说明：{key}");
        count += 1;
    }
    let total = DRAG.len()
        + WINDOW_BEHAVIOR.len()
        + SWITCH.len()
        + APPEARANCE.len()
        + 1
        + MISC_TOGGLES.len();
    assert_eq!(count, total);
    assert_eq!(toggle_setting(0), Some(DRAG[0].0));
    assert_eq!(toggle_setting(24), Some(LABEL_TOGGLE.0));
    assert_eq!(toggle_setting(25), Some(MISC_TOGGLES[0].0));
    let autostart = i32::try_from(ID_AUTOSTART_TOGGLE).unwrap_or(0);
    assert_eq!(desc_key(autostart), Some("tip_autostart"));
    assert!(desc_key(9999).is_none());
    assert!(desc_key(-1).is_none());
}
