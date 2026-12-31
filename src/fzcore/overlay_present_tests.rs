use windows::Win32::Foundation::RECT;

use super::{needs_alpha, needs_geometry, Applied};

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn alpha_is_reapplied_only_when_value_changes() {
    let state = Applied {
        alpha: 120,
        rect: rect(0, 0, 800, 600),
    };
    assert!(!needs_alpha(Some(&state), 120));
    assert!(needs_alpha(Some(&state), 121));
    // 首次显示（无状态）必须套用
    assert!(needs_alpha(None, 120));
}

#[test]
fn geometry_is_reapplied_only_when_rect_or_visibility_changes() {
    let state = Applied {
        alpha: 120,
        rect: rect(0, 0, 800, 600),
    };
    assert!(!needs_geometry(Some(&state), rect(0, 0, 800, 600), true));
    assert!(needs_geometry(Some(&state), rect(0, 0, 800, 600), false));
    assert!(needs_geometry(Some(&state), rect(1, 0, 801, 600), true));
    assert!(needs_geometry(None, rect(0, 0, 800, 600), true));
}
