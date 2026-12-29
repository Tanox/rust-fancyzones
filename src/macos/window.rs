//! macOS 设置面板窗口构建：一个固定坐标的 NSWindow（标题 + 4 个开关 + 3 个文本框 +
//! 布局/显示器下拉框 + 套用/保存/重新载入按钮 + 状态栏）。

use super::controls::{
    make_button, make_checkbox, make_field, make_label, make_popup, make_status_label,
};
use super::ffi::{CGRect, Id};
use super::msg::{msg0_id, msg_init_window, msg_void0, msg_void1_bool, msg_void1_id};
use super::objc::{cls, nsstring};
use super::panel::refresh_from_store;
use super::state::{lock_state, UiState};

pub const WINDOW_WIDTH: f64 = 660.0;
pub const WINDOW_HEIGHT: f64 = 540.0;

/// NSWindowStyleMask：Titled | Closable | Miniaturizable；NSBackingStoreBuffered。
const WINDOW_STYLE_MASK: u64 = 1 | 2 | 4;
const BACKING_STORE_BUFFERED: u64 = 2;

/// 以内容区左上角为原点换算 AppKit 矩形（AppKit 原点在左下角）。
fn rect_top(left: f64, top: f64, width: f64, height: f64) -> CGRect {
    CGRect::new(left, WINDOW_HEIGHT - top - height, width, height)
}

pub unsafe fn build_settings_window() {
    let delegate = lock_state().delegate.unwrap_or(0) as Id;
    let win = msg0_id(cls("NSWindow") as Id, "alloc");
    let content_rect = CGRect::new(0.0, 0.0, WINDOW_WIDTH, WINDOW_HEIGHT);
    let win = msg_init_window(
        win,
        "initWithContentRect:styleMask:backing:defer:",
        content_rect,
        WINDOW_STYLE_MASK,
        BACKING_STORE_BUFFERED,
        false,
    );
    if win.is_null() {
        return;
    }
    msg_void1_id(win, "setTitle:", nsstring("rust-fancyzones 设置（macOS）"));
    msg_void1_bool(win, "setReleasedWhenClosed:", false);
    msg_void0(win, "center");
    let content = msg0_id(win, "contentView");

    let mut st = UiState::default();

    let header = make_label(
        "rust-fancyzones 设置（macOS 原生面板）",
        rect_top(20.0, 12.0, 620.0, 24.0),
    );
    msg_void1_id(content, "addSubview:", header);
    let hint = make_label(
        "与 Windows 版共用 settings.json 配置格式；修改后点「保存设置」。",
        rect_top(20.0, 36.0, 620.0, 20.0),
    );
    msg_void1_id(content, "addSubview:", hint);

    let toggle_defs = [
        ("fancyzones_shiftDrag", "按住 Shift 拖动时启用分区布局"),
        ("fancyzones_overrideSnapHotkeys", "覆盖系统贴靠热键"),
        ("fancyzones_quickLayoutSwitch", "快速切换布局"),
        ("fancyzones_showZoneNumber", "拖动时显示分区编号"),
    ];
    for (index, (key, title)) in toggle_defs.iter().enumerate() {
        let top = 66.0 + index as f64 * 28.0;
        let checkbox = make_checkbox(
            title,
            rect_top(20.0, top, 620.0, 24.0),
            delegate,
            "toggleChanged:",
        );
        msg_void1_id(content, "addSubview:", checkbox);
        st.toggles.push(((*key).to_string(), checkbox as usize));
    }

    let opacity_label = make_label("高亮不透明度（0–100）", rect_top(20.0, 190.0, 190.0, 20.0));
    msg_void1_id(content, "addSubview:", opacity_label);
    let opacity_field = make_field(rect_top(220.0, 186.0, 80.0, 24.0));
    msg_void1_id(content, "addSubview:", opacity_field);
    st.opacity_field = Some(opacity_field as usize);

    let color_label = make_label("分区高亮颜色", rect_top(20.0, 224.0, 190.0, 20.0));
    msg_void1_id(content, "addSubview:", color_label);
    let color_field = make_field(rect_top(220.0, 220.0, 180.0, 24.0));
    msg_void1_id(content, "addSubview:", color_field);
    st.color_field = Some(color_field as usize);

    let excluded_label = make_label("排除应用（用 | 分隔）", rect_top(20.0, 258.0, 190.0, 20.0));
    msg_void1_id(content, "addSubview:", excluded_label);
    let excluded_field = make_field(rect_top(220.0, 254.0, 420.0, 24.0));
    msg_void1_id(content, "addSubview:", excluded_field);
    st.excluded_field = Some(excluded_field as usize);

    let section = make_label(
        "布局套用（授予辅助功能权限后，拖动窗口松手即按光标所在分区吸附）",
        rect_top(20.0, 296.0, 620.0, 20.0),
    );
    msg_void1_id(content, "addSubview:", section);

    let layout_label = make_label("布局", rect_top(20.0, 330.0, 60.0, 20.0));
    msg_void1_id(content, "addSubview:", layout_label);
    let layout_popup = make_popup(rect_top(90.0, 326.0, 540.0, 26.0));
    msg_void1_id(content, "addSubview:", layout_popup);
    st.layout_popup = Some(layout_popup as usize);

    let display_label = make_label("显示器", rect_top(20.0, 366.0, 60.0, 20.0));
    msg_void1_id(content, "addSubview:", display_label);
    let display_popup = make_popup(rect_top(90.0, 362.0, 540.0, 26.0));
    msg_void1_id(content, "addSubview:", display_popup);
    st.display_popup = Some(display_popup as usize);

    let apply_button = make_button(
        "套用到所选显示器",
        rect_top(90.0, 402.0, 170.0, 30.0),
        delegate,
        "applyLayout:",
    );
    msg_void1_id(content, "addSubview:", apply_button);

    let save_button = make_button(
        "保存设置",
        rect_top(20.0, 448.0, 110.0, 32.0),
        delegate,
        "saveSettings:",
    );
    msg_void1_id(content, "addSubview:", save_button);

    let reload_button = make_button(
        "重新载入",
        rect_top(145.0, 448.0, 110.0, 32.0),
        delegate,
        "reloadSettings:",
    );
    msg_void1_id(content, "addSubview:", reload_button);

    let status = make_status_label(rect_top(20.0, 490.0, 620.0, 40.0));
    msg_void1_id(content, "addSubview:", status);
    st.status_label = Some(status as usize);
    st.window = Some(win as usize);

    refresh_from_store(&mut st);
    *lock_state() = st;
    msg_void1_id(win, "makeKeyAndOrderFront:", std::ptr::null_mut());
}
