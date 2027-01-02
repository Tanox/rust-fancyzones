//! 设置面板控件 ID 常量（`ui.rs` 用 `use ids::*` 统一导出给各 `ui_*` 子模块）。

pub(super) const ID_SAVE: usize = 100;
pub(super) const ID_CLOSE: usize = 101;
pub(super) const ID_OPEN_CFG: usize = 102;
pub(super) const ID_COLOR: usize = 103;
pub(super) const ID_APPLY_LAYOUT: usize = 104;
pub(super) const ID_CHECK_UPDATE: usize = 105;
pub(super) const ID_AUTOSTART_TOGGLE: usize = 106;
pub(super) const ID_OPEN_HOME: usize = 107;
pub(super) const ID_OPEN_LICENSE: usize = 108;
/// 界面语言下拉：故意落在 `ID_COMBO_BASE..ID_COMBO_BASE + combos.len()` 之外，
/// 免得被 `CBN_SELCHANGE` 的区间分支抢走（`handle_command` 里本分支排在区间分支之前）。
pub(super) const ID_LANG_COMBO: usize = 109;
pub(super) const ID_TRACK: usize = 110;
pub(super) const ID_MONITOR: usize = 111;
/// 排除应用列表（单列 SysListView32）。
pub(super) const ID_EXCLUDED: usize = 112;
pub(super) const ID_LIST: usize = 120;
pub(super) const ID_HOTKEY: usize = 140;
pub(super) const ID_SWATCH: usize = 150;
pub(super) const ID_COLOR_BASE: usize = 160;
pub(super) const ID_INT_BASE: usize = 170;
pub(super) const ID_EXPORT_BACKUP: usize = 180;
pub(super) const ID_RESTORE_BACKUP: usize = 181;
pub(super) const ID_OPEN_BACKUP_DIR: usize = 182;
pub(super) const ID_ADD_EXCLUDED: usize = 183;
pub(super) const ID_DEL_EXCLUDED: usize = 184;
/// 底栏的搜索框（按文字过滤分组，T-88f 后半）。
pub(super) const ID_SEARCH: usize = 185;
pub(super) const ID_COMBO_BASE: usize = 190;
pub(super) const ID_TOGGLE_BASE: usize = 200;
