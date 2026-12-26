//! 模态对话框重入保护（Windows UI 线程）。
//!
//! `MessageBoxW` / `ChooseColorW` / `TrackPopupMenu` 等模态调用会在同一线程
//! 重入派发 `WM_PAINT` / `WM_TIMER` / `WM_COMMAND` 等消息；窗口过程若此时仍持有
//! `&mut Form` / `&mut Tray`，重叠的可变引用构成 Rust 别名 UB。
//! 进入模态调用前用 `ModalGuard::enter()` 标记，各窗口过程在读取 `GWLP_USERDATA`
//! 之前调用 `modal_active()`，重入消息直接交 `DefWindowProcW`。
//! 普通 `SendMessageW` 子控件通知转发不受影响（未进入模态）。

use std::cell::Cell;

thread_local! {
    static MODAL: Cell<bool> = const { Cell::new(false) };
}

/// 模态作用域守卫：仅最外层守卫负责退出时复位标志。
pub(crate) struct ModalGuard {
    owner: bool,
}

impl ModalGuard {
    pub(crate) fn enter() -> Self {
        let owner = !MODAL.with(|flag| flag.replace(true));
        Self { owner }
    }
}

impl Drop for ModalGuard {
    fn drop(&mut self) {
        if self.owner {
            MODAL.with(|flag| flag.set(false));
        }
    }
}

/// 当前线程是否处于模态调用中。
pub(crate) fn modal_active() -> bool {
    MODAL.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::{modal_active, ModalGuard};

    #[test]
    fn guard_marks_modal_scope() {
        assert!(!modal_active());
        {
            let _guard = ModalGuard::enter();
            assert!(modal_active());
            {
                let nested = ModalGuard::enter();
                assert!(modal_active());
                drop(nested);
                assert!(modal_active());
            }
        }
        assert!(!modal_active());
    }
}
