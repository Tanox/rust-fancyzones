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
//! | 本体主窗口 | +3 … +11 | 见下方 `core` 分组（键盘 / 拖拽 / 新窗口 / 配置变更 / 编辑器参数 / 寻找指针 / WinEvent） |
//! | 托盘隐藏消息窗口 | +1、+4、+21、+22、+23 | 托盘回调、打开设置、更新检查回执、更新套用回执、提权警告气泡 |
//! | 设置面板窗口 | +2、+3 | 脏标记、重新翻译 |
//!
//! 新消息先在本表对应窗口分组里登记（取名、写注释说明 `wParam` / `lParam`），再在消费点使用，
//! 并在测试里加进该组清单；不要在自己模块里就地 `const WM_XXX: u32 = WM_APP + n;`。

use windows::Win32::UI::WindowsAndMessaging::WM_APP;

/// 本体主窗口（`rust-fancyzones --core` 的隐藏消息窗口）的消息号。
///
/// 定义放在这个中性模块（不属于 `fzcore`），外壳侧引用消息号时不必依赖本体模块；
/// 本体各消费点用 `crate::wm_app_ids::core::…` 取用，调用点语义不变。
pub(crate) mod core {
    use super::WM_APP;

    /// 键盘钩子按键消息（`wParam` = 虚拟键码，`lParam` = 修饰键位掩码）。
    pub(crate) const WM_APP_KB_KEY: u32 = WM_APP + 3;
    /// 拖拽鼠标钩子事件（`wParam` = 事件种类）。
    pub(crate) const WM_APP_DRAG_MOUSE: u32 = WM_APP + 4;
    /// 新窗口出现（`wParam` = 新窗口句柄原始值）。
    pub(crate) const WM_APP_NEW_WINDOW: u32 = WM_APP + 5;
    /// 配置目录有文件变化（`wParam` / `lParam` 不使用）。
    pub(crate) const WM_APP_CONFIG_CHANGED: u32 = WM_APP + 6;
    /// 按键释放（仅旋转预览激活时投递；`wParam` = 虚拟键码，`lParam` = 释放后的修饰键位掩码）。
    pub(crate) const WM_APP_KB_UP: u32 = WM_APP + 7;
    /// 晃动鼠标触发指针放大动画。
    pub(crate) const WM_APP_FIND_MOUSE: u32 = WM_APP + 8;
    /// 写编辑器参数请求（同步回执：`LRESULT` 1 成功 / 0 失败）。
    pub(crate) const WM_APP_EDITOR_PARAMS: u32 = WM_APP + 9;
    /// 放大指针动画期间光标移动（仅动画激活时投递；坐标另存原子量，`wParam`/`lParam` 不使用）。
    pub(crate) const WM_APP_FIND_MOUSE_CURSOR: u32 = WM_APP + 10;
    /// WinEvent 队列唤醒：`win_event_proc` 只把事件记进 `win_event_queue`，由主窗口过程取走处理
    /// （`wParam` / `lParam` 不使用，队列自带内容）。
    pub(crate) const WM_APP_WIN_EVENT: u32 = WM_APP + 11;

    /// 下一个可用的本体消息号：新增消息时取它，否则号段会出现空洞。
    /// 只在单测里核「号段连续」，release 构建不带它。
    #[cfg(test)]
    pub(crate) const NEXT_FREE: u32 = WM_APP + 12;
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
