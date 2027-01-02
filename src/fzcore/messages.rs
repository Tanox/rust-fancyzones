//! 本体主窗口自定义消息号（`WM_APP + n`）的唯一登记处。
//!
//! 占号规则：新消息取下一个未用号段并在本表登记，同时在 `messages_tests.rs` 加互异断言；
//! 各消费模块用 `pub(crate) use super::messages::…;` 保留原常量名，调用点零改动。
//! 当前占用：+3 键盘按键、+4 拖拽鼠标、+5 新窗口、+6 配置变更、+7 按键释放、
//! +8 晃动鼠标触发、+9 写编辑器参数请求、+10 放大指针时光标移动、+11 WinEvent 队列唤醒；
//! 下一可用号 `WM_APP + 12`。
//! 全仓库（本体 / 托盘 / 设置面板）的消息号总表见 `crate::wm_app_ids`。

use windows::Win32::UI::WindowsAndMessaging::WM_APP;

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
/// 放大指针动画期间光标移动（仅动画激活时投递，钩子合并投递；坐标另存原子量，`wParam`/`lParam` 不使用）。
pub(crate) const WM_APP_FIND_MOUSE_CURSOR: u32 = WM_APP + 10;
/// WinEvent 队列唤醒：`win_event_proc` 只把事件记进 `win_event_queue`，由主窗口过程取走处理
/// （`wParam` / `lParam` 不使用，队列自带内容）。
pub(crate) const WM_APP_WIN_EVENT: u32 = WM_APP + 11;

#[cfg(test)]
#[path = "messages_tests.rs"]
mod tests;
