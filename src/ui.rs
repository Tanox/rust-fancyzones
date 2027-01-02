//! 设置面板：Win32 原生控件手工布局（分组框、自绘开关、下拉、滑块、列表、多行编辑、热键框）；实现按职责拆分到各 ui_* 子模块（构建、布局、动作、热键框、样例块、滚动、窗体）。

use windows::Win32::Foundation::HWND;

use crate::atomic_hwnd::AtomicHwnd;

static SETTINGS_HWND: AtomicHwnd = AtomicHwnd::new();

use crate::wm_app_ids::panel::{WM_DIRTY, WM_RETRANSLATE};

#[path = "ui/ui_ids.rs"]
mod ids;
use ids::*;

#[path = "ui/ui_form_state.rs"]
pub(super) mod state;
use state::{Collections, Controls, Data, Inputs, Metrics, Pane, Rows};

struct Form {
    hwnd: HWND,
    /// 字体与度量（`dpi`/`scale`/`font`/`mono`）。
    metrics: Metrics,
    /// 配置内存态与脏标记（`store`/`dirty`/`color`）。
    data: Data,
    /// 滚动容器与页签状态（`content_h`/`view_h`/`scroll_y` 也在里面）。
    pane: Pane,
    /// 分组框、分组定义与子控件摆放表。
    rows: Rows,
    /// 控件集合与数据集合（开关/下拉/热键/颜色/整数行、文案登记表、布局与显示器与备份）。
    collections: Collections,
    /// 输入类控件（`edit`/`track`/`track_value`/`swatch`/`list`/`monitor_list`/`lang_combo`/`backup_list`）。
    inputs: Inputs,
    /// 底栏与备份区的动作型控件（`btn_save`/`btn_close`/…/`btn_open_backup_dir`）。
    controls: Controls,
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
        (base as f32 * self.metrics.scale).round() as i32
    }
}

#[path = "ui/ui_about.rs"]
mod about;
#[path = "ui/ui_backup.rs"]
mod backup;
#[path = "ui/ui_backup_dialog.rs"]
mod backup_dialog;
#[path = "ui/ui_backup_restore.rs"]
mod backup_restore;
#[path = "ui/ui_classes.rs"]
mod classes;
#[path = "ui/ui_combo.rs"]
mod combo;
#[path = "ui/ui_excluded_ops.rs"]
mod excluded_ops;
#[path = "ui/ui_excluded_pick.rs"]
mod excluded_pick;
#[path = "ui/ui_first_run.rs"]
mod first_run;
#[path = "ui/ui_form_about.rs"]
mod form_about;
#[path = "ui/ui_form_appearance.rs"]
mod form_appearance;
#[path = "ui/ui_form_apply.rs"]
mod form_apply;
#[path = "ui/ui_form_autostart.rs"]
mod form_autostart;
#[path = "ui/ui_form_build.rs"]
mod form_build;
#[path = "ui/ui_form_color.rs"]
mod form_color;
#[path = "ui/ui_form_excluded.rs"]
mod form_excluded;
#[path = "ui/ui_form_fields.rs"]
mod form_fields;
#[path = "ui/ui_form_hotkey_field.rs"]
mod form_hotkey_field;
#[path = "ui/ui_form_layout.rs"]
mod form_layout;
#[path = "ui/ui_form_layout_bars.rs"]
mod form_layout_bars;
#[path = "ui/ui_form_layout_fill.rs"]
mod form_layout_fill;
#[path = "ui/ui_form_layout_paint.rs"]
mod form_layout_paint;
#[path = "ui/ui_form_panes.rs"]
mod form_panes;
#[path = "ui/ui_form_reload.rs"]
mod form_reload;
#[path = "ui/ui_form_restyle.rs"]
mod form_restyle;
#[path = "ui/ui_form_rows.rs"]
mod form_rows;
#[path = "ui/ui_form_save.rs"]
mod form_save;
#[path = "ui/ui_form_window.rs"]
mod form_window;
#[path = "ui/ui_group.rs"]
mod group;
#[path = "ui/ui_group_paint.rs"]
mod group_paint;
#[path = "ui/ui_hotkey.rs"]
mod hotkey;
#[path = "ui/ui_int_guard.rs"]
mod int_guard;
#[path = "ui/ui_lang.rs"]
mod lang;
#[path = "ui/ui_metrics.rs"]
mod metrics;
#[path = "ui/ui_open.rs"]
mod open;
#[path = "ui/ui_open_size.rs"]
mod open_size;
#[path = "ui/ui_retranslate.rs"]
mod retranslate;
#[path = "ui/ui_scroll.rs"]
mod scroll;
#[path = "ui/ui_search.rs"]
mod search;
#[path = "ui/ui_search_filter.rs"]
mod search_filter;
#[path = "ui/ui_swatch.rs"]
mod swatch;
#[path = "ui/ui_tabs.rs"]
mod tabs;
#[path = "ui/ui_theme.rs"]
mod theme;
#[path = "ui/ui_toggle.rs"]
mod toggle;
#[path = "ui/ui_tooltip.rs"]
mod tooltip;
#[path = "ui/ui_widgets.rs"]
mod widgets;

pub use lang::refresh_language;
pub use open::{dispatch_dialog_message, open};
