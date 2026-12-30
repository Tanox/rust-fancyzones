//! 设置面板：Win32 原生控件手工布局（分组框、复选框、滑块、列表、多行编辑、热键框）；实现按职责拆分到各 ui_* 子模块（构建、布局、动作、热键框、样例块、滚动、窗体）。

use std::sync::atomic::AtomicIsize;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HFONT;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;

use crate::layouts::LayoutView;
use crate::monitors::Monitor;
use crate::store::Store;

static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);

const WM_DIRTY: u32 = WM_APP + 2;

const ID_SAVE: usize = 100;
const ID_CLOSE: usize = 101;
const ID_OPEN_CFG: usize = 102;
const ID_COLOR: usize = 103;
const ID_APPLY_LAYOUT: usize = 104;
const ID_CHECK_UPDATE: usize = 105;
const ID_AUTOSTART_TOGGLE: usize = 106;
const ID_OPEN_HOME: usize = 107;
const ID_OPEN_LICENSE: usize = 108;
const ID_TRACK: usize = 110;
const ID_MONITOR: usize = 111;
const ID_LIST: usize = 120;
const ID_EDIT: usize = 130;
const ID_HOTKEY: usize = 140;
const ID_SWATCH: usize = 150;
const ID_COLOR_BASE: usize = 160;
const ID_INT_BASE: usize = 170;
const ID_EXPORT_BACKUP: usize = 180;
const ID_RESTORE_BACKUP: usize = 181;
const ID_OPEN_BACKUP_DIR: usize = 182;
const ID_TOGGLE_BASE: usize = 200;

struct Placement {
    hwnd: HWND,
    group: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    stretch: bool,
}

struct ColorField {
    id: &'static str,
    swatch: HWND,
    color: String,
}

struct IntField {
    id: &'static str,
    edit: HWND,
    default: i32,
    min: i32,
    max: i32,
}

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
const MISC_TOGGLE: (&str, bool) = ("use_cursorpos_editor_startupscreen", true);

const APPEARANCE: [(&str, bool); 2] = [
    ("fancyzones_showZoneNumber", true),
    ("fancyzones_systemTheme", true),
];

const WS_TABSTOP_BIT: u32 = 0x0001_0000;
const WS_VSCROLL_BIT: u32 = 0x0020_0000;
const WS_EX_CLIENTEDGE_BIT: u32 = 0x0000_0200;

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
#[path = "ui_classes.rs"]
mod classes;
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
#[path = "ui_form_hotkey_field.rs"]
mod form_hotkey_field;
#[path = "ui_form_layout.rs"]
mod form_layout;
#[path = "ui_form_layout_paint.rs"]
mod form_layout_paint;
#[path = "ui_form_panes.rs"]
mod form_panes;
#[path = "ui_form_rows.rs"]
mod form_rows;
#[path = "ui_form_save.rs"]
mod form_save;
#[path = "ui_form_window.rs"]
mod form_window;
#[path = "ui_hotkey.rs"]
mod hotkey;
#[path = "ui_metrics.rs"]
mod metrics;
#[path = "ui_open.rs"]
mod open;
#[path = "ui_open_size.rs"]
mod open_size;
#[path = "ui_scroll.rs"]
mod scroll;
#[path = "ui_swatch.rs"]
mod swatch;
#[path = "ui_tabs.rs"]
mod tabs;
#[path = "ui_tooltip.rs"]
mod tooltip;
#[path = "ui_widgets.rs"]
mod widgets;

pub use open::{dispatch_dialog_message, open};
