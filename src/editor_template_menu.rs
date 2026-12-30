//! 「新建」按钮的模板选择菜单：在按钮上方弹出内置网格模板列表，返回所选模板下标。

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::editor_templates::TEMPLATES;
use crate::{i18n, platform as p};

/// 在锚点按钮处弹出模板菜单；取消返回 `None`。
pub(crate) fn choose(owner: HWND, anchor: HWND) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for (i, tpl) in TEMPLATES.iter().enumerate() {
            let label = p::wide(i18n::t(tpl.label_key));
            let _ = AppendMenuW(menu, MF_STRING, i + 1, PCWSTR(label.as_ptr()));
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
        (cmd > 0).then(|| cmd - 1)
    }
}
