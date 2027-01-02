//! 「默认」按钮的默认布局菜单：把选中布局设为水平/垂直默认，或恢复内置默认。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::{i18n, platform as p};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Set { vertical: bool },
    Reset { vertical: bool },
}

/// 菜单项：`cmd` 为 0 表示分隔线，否则为 `TrackPopupMenu` 返回的命令号与词条键。
const ITEMS: [(usize, &str); 5] = [
    (1, "editor_default_set_h"),
    (2, "editor_default_set_v"),
    (0, ""),
    (3, "editor_default_reset_h"),
    (4, "editor_default_reset_v"),
];

fn action_for(cmd: usize) -> Option<Action> {
    match cmd {
        1 => Some(Action::Set { vertical: false }),
        2 => Some(Action::Set { vertical: true }),
        3 => Some(Action::Reset { vertical: false }),
        4 => Some(Action::Reset { vertical: true }),
        _ => None,
    }
}

/// 在锚点按钮处弹出默认布局菜单；取消返回 `None`。
pub(crate) fn choose(owner: HWND, anchor: HWND) -> Option<Action> {
    // SAFETY: 弹出菜单句柄由本函数创建、循环填项后在 `TrackPopupMenu` 收尾处销毁；
    // 菜单项文本都是 `w!` 宏的静态宽串，`AppendMenuW` 只拷贝。
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for (cmd, key) in ITEMS {
            if cmd == 0 {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                continue;
            }
            let label = p::wide(i18n::t(key));
            let _ = AppendMenuW(menu, MF_STRING, cmd, PCWSTR(label.as_ptr()));
        }
        let mut rect = RECT::default();
        let _ = GetWindowRect(anchor, &mut rect);
        let _ = SetForegroundWindow(owner);
        // 跟踪菜单是模态循环：期间窗口过程可能重入，禁止再构造 &mut Editor
        let cmd = {
            let _guard = crate::reentry::ModalGuard::enter();
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
                rect.left,
                rect.top,
                Some(0),
                owner,
                None,
            )
            .0 as usize;
            let _ = PostMessageW(
                Some(owner),
                WM_NULL,
                WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            );
            let _ = DestroyMenu(menu);
            cmd
        };
        action_for(cmd)
    }
}
