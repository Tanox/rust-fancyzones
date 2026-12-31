//! 设置面板：Win32 原生控件手工布局（分组框、自绘开关、下拉、滑块、列表、多行编辑、热键框）；实现按职责拆分到各 ui_* 子模块（构建、布局、动作、热键框、样例块、滚动、窗体）。

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HFONT;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;

use crate::atomic_hwnd::AtomicHwnd;
use crate::layouts::LayoutView;
use crate::monitors::Monitor;
use crate::store::Store;

static SETTINGS_HWND: AtomicHwnd = AtomicHwnd::new();

const WM_DIRTY: u32 = WM_APP + 2;
/// 托盘切换语言后投递给已打开面板的「原地换文案」消息（同进程，`PostMessageW` 投递）。
const WM_RETRANSLATE: u32 = WM_APP + 3;

#[path = "ui_ids.rs"]
mod ids;
use ids::*;

struct Form {
    hwnd: HWND,
    tip: HWND,
    colors: Vec<ColorField>,
    ints: Vec<IntField>,
    dpi: u32,
    scale: f32,
    store: Store,
    scroll: HWND,
    tab: HWND,
    tab_index: usize,
    tab_scroll: Vec<i32>,
    groups: Vec<HWND>,
    group_defs: Vec<(&'static str, i32)>,
    placements: Vec<Placement>,
    scroll_y: i32,
    content_h: i32,
    view_h: i32,
    dirty: bool,
    toggles: Vec<(&'static str, HWND)>,
    combos: Vec<(&'static str, HWND)>,
    edit: HWND,
    track: HWND,
    track_value: HWND,
    swatch: HWND,
    hotkeys: Vec<(&'static str, HWND)>,
    color: String,
    list: HWND,
    gray: Vec<bool>,
    layout_list: Vec<LayoutView>,
    monitors: Vec<Monitor>,
    monitor_list: HWND,
    btn_apply: HWND,
    font: HFONT,
    mono: HFONT,
    btn_save: HWND,
    btn_close: HWND,
    btn_open: HWND,
    btn_update: HWND,
    autostart_box: HWND,
    backup_list: HWND,
    btn_export_backup: HWND,
    btn_restore_backup: HWND,
    btn_open_backup_dir: HWND,
    backup_infos: Vec<crate::backup_export::BackupInfo>,
    /// 文案注册表：(词条键, 控件句柄)；`retranslate()` 遍历它原地换字，不重建控件。
    labels: Vec<(&'static str, HWND)>,
    /// 「界面语言」下拉（`ID_LANG_COMBO`，故意不在 `ID_COMBO_BASE` 区间内）。
    lang_combo: HWND,
}

// 开关文案按设置键名走 i18n 词条表，同一份键在四语言里一一对应
const DRAG: [(&str, bool); 8] = [
    ("fancyzones_shiftDrag", true),
    ("fancyzones_mouseSwitch", false),
    ("fancyzones_mouseMiddleClickSpanningMultipleZones", false),
    ("fancyzones_overrideSnapHotkeys", false),
    ("fancyzones_makeDraggedWindowTransparent", true),
    ("fancyzones_allowChildWindowSnap", false),
    ("fancyzones_allowPopupWindowSnap", false),
    ("fancyzones_disableRoundCornersOnSnap", false),
];

const WINDOW_BEHAVIOR: [(&str, bool); 9] = [
    ("fancyzones_zoneSetChange_moveWindows", false),
    ("fancyzones_displayOrWorkAreaChange_moveWindows", true),
    ("fancyzones_appLastZone_moveWindows", false),
    ("fancyzones_openWindowOnActiveMonitor", false),
    ("fancyzones_restoreSize", false),
    ("fancyzones_moveWindowAcrossMonitors", false),
    ("fancyzones_span_zones_across_monitors", false),
    ("fancyzones_show_on_all_monitors", false),
    ("fancyzones_moveWindowsBasedOnPosition", false),
];

const SWITCH: [(&str, bool); 5] = [
    ("fancyzones_quickLayoutSwitch", true),
    ("fancyzones_flashZonesOnQuickSwitch", true),
    ("fancyzones_mouseWheelLayoutSwitch", false),
    ("fancyzones_windowSwitching", true),
    ("fancyzones_monitorRotation", false),
];

const LABEL_TOGGLE: (&str, bool) = ("fancyzones_layoutNameLabelEnabled", true);
const MISC_TOGGLES: [(&str, bool); 4] = [
    ("use_cursorpos_editor_startupscreen", true),
    ("enable_warnings_elevated_apps", true),
    ("find_my_mouse", true),
    ("find_my_mouse_glow", false),
];

const APPEARANCE: [(&str, bool); 2] = [
    ("fancyzones_showZoneNumber", true),
    ("fancyzones_systemTheme", true),
];

const WS_TABSTOP_BIT: u32 = crate::w32::WS_TABSTOP;
const WS_VSCROLL_BIT: u32 = crate::w32::WS_VSCROLL;
const WS_EX_CLIENTEDGE_BIT: u32 = 0x0000_0200;

pub(super) use widgets::{ColorField, IntField, Placement};

impl Form {
    fn px(&self, base: i32) -> i32 {
        (base as f32 * self.scale).round() as i32
    }
}

#[path = "ui_about.rs"]
mod about;
#[path = "ui_backup.rs"]
mod backup;
#[path = "ui_backup_dialog.rs"]
mod backup_dialog;
#[path = "ui_backup_restore.rs"]
mod backup_restore;
#[path = "ui_classes.rs"]
mod classes;
#[path = "ui_combo.rs"]
mod combo;
#[path = "ui_form_about.rs"]
mod form_about;
#[path = "ui_form_appearance.rs"]
mod form_appearance;
#[path = "ui_form_apply.rs"]
mod form_apply;
#[path = "ui_form_autostart.rs"]
mod form_autostart;
#[path = "ui_form_build.rs"]
mod form_build;
#[path = "ui_form_color.rs"]
mod form_color;
#[path = "ui_form_fields.rs"]
mod form_fields;
#[path = "ui_form_hotkey_field.rs"]
mod form_hotkey_field;
#[path = "ui_form_layout.rs"]
mod form_layout;
#[path = "ui_form_layout_fill.rs"]
mod form_layout_fill;
#[path = "ui_form_layout_paint.rs"]
mod form_layout_paint;
#[path = "ui_form_panes.rs"]
mod form_panes;
#[path = "ui_form_reload.rs"]
mod form_reload;
#[path = "ui_form_rows.rs"]
mod form_rows;
#[path = "ui_form_save.rs"]
mod form_save;
#[path = "ui_form_window.rs"]
mod form_window;
#[path = "ui_hotkey.rs"]
mod hotkey;
#[path = "ui_lang.rs"]
mod lang;
#[path = "ui_metrics.rs"]
mod metrics;
#[path = "ui_open.rs"]
mod open;
#[path = "ui_open_size.rs"]
mod open_size;
#[path = "ui_retranslate.rs"]
mod retranslate;
#[path = "ui_scroll.rs"]
mod scroll;
#[path = "ui_swatch.rs"]
mod swatch;
#[path = "ui_tabs.rs"]
mod tabs;
#[path = "ui_toggle.rs"]
mod toggle;
#[path = "ui_tooltip.rs"]
mod tooltip;
#[path = "ui_widgets.rs"]
mod widgets;

pub use lang::refresh_language;
pub use open::{dispatch_dialog_message, open};
