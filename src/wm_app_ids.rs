//! 全仓库各个窗口的自定义消息号（`WM_APP + n`）的唯一登记处。
//!
//! Windows 的 `WM_APP` 号段对同一窗口过程**不能重叠**：不同窗口用同一个号是允许的（消息只投给
//! 自己的窗口），但同一窗口里两个语义用同一个号就是静默串台。因此本表**按窗口分组**登记，
//! `wm_app_ids_tests.rs` 逐组做互异断言。
//!
//! 占号现状（`+n` 表示 `WM_APP + n`）：
//!
//! | 窗口 | 号段 | 说明 |
//! |---|---|---|
//! | 本体主窗口 | +3 … +11 | 见 `fzcore\messages.rs`（键盘 / 拖拽 / 新窗口 / 配置变更 / 编辑器参数 / 寻找指针） |
//! | 托盘隐藏消息窗口 | +1、+4、+21、+22、+23 | 托盘回调、打开设置、更新检查回执、更新套用回执、提权警告气泡 |
//! | 设置面板窗口 | +2、+3 | 脏标记、重新翻译 |
//!
//! 新消息先在本表对应窗口分组里登记（取名、写注释说明 `wParam` / `lParam`），再在消费点使用，
//! 并在测试里加进该组清单；不要在自己模块里就地 `const WM_XXX: u32 = WM_APP + n;`。

use windows::Win32::UI::WindowsAndMessaging::WM_APP;

/// 本体主窗口（`rust-fancyzones-core`）的消息号，实体定义在 `fzcore\messages.rs`。
pub(crate) mod core {
    #[allow(unused_imports)]
    pub(crate) use crate::fzcore::messages::{
        WM_APP_CONFIG_CHANGED, WM_APP_DRAG_MOUSE, WM_APP_EDITOR_PARAMS, WM_APP_FIND_MOUSE,
        WM_APP_FIND_MOUSE_CURSOR, WM_APP_KB_KEY, WM_APP_KB_UP, WM_APP_NEW_WINDOW, WM_APP_WIN_EVENT,
    };
}

/// 托盘隐藏消息窗口（`rust-fancyzones-tray`）的消息号。
pub(crate) mod tray {
    use super::WM_APP;

    /// 托盘回调消息（`lParam` = 鼠标消息，`wParam` = 图标 id）。
    pub const WM_TRAY: u32 = WM_APP + 1;
    /// 请求打开设置面板（无参数；双击托盘图标或菜单项都投这条）。
    pub const WM_OPEN_SETTINGS: u32 = WM_APP + 4;
    /// 后台更新检查完成（`wParam` = 结果种类）。
    pub const WM_UPDATE_CHECKED: u32 = WM_APP + 21;
    /// 更新包已下载并套用（失败原因另存 `apply-result.txt`）。
    pub const WM_UPDATE_APPLIED: u32 = WM_APP + 22;
    /// 提权警告气泡显示请求。
    pub const WM_ELEVATION_WARNING: u32 = WM_APP + 23;
}

/// 设置面板窗口（`rust-fancyzones-settings`）的消息号。
pub(crate) mod panel {
    use super::WM_APP;

    /// 控件改动后的脏标记（防抖保存用）。
    pub(crate) const WM_DIRTY: u32 = WM_APP + 2;
    /// 界面语言切换后重新翻译全部控件。
    pub(crate) const WM_RETRANSLATE: u32 = WM_APP + 3;
}

#[cfg(test)]
#[path = "wm_app_ids_tests.rs"]
mod tests;
