//! 选一个要排除的 exe：复用已启用的 Win32 Shell COM 接口，无新增依赖。
//! COM apartment 与 `PWSTR` 均按 RAII 口径释放；调用方须持有 `ModalGuard`。

use std::path::PathBuf;

use windows::core::w;
use windows::Win32::Foundation::{HWND, S_OK};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM,
    SIGDN_FILESYSPATH,
};

use crate::platform as p;

/// 打开「选择应用程序」对话框，返回所选 exe 的绝对路径；用户取消返回 `None`。
pub(super) fn pick_exe(owner: HWND) -> Option<PathBuf> {
    // SAFETY: 单线程 STA 初始化，无指针参数；`S_OK` 表示本次初始化、需配对 `CoUninitialize`，
    // `S_FALSE` 表示线程已初始化、不得再释放。
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let owns_apartment = hr == S_OK;
    let picked = pick_exe_inner(owner);
    if owns_apartment {
        // SAFETY: 只在上面拿到 `S_OK` 时配对释放。
        unsafe { CoUninitialize() };
    }
    picked
}

fn pick_exe_inner(owner: HWND) -> Option<PathBuf> {
    let filter = [COMDLG_FILTERSPEC {
        pszName: w!("EXE (*.exe)"),
        pszSpec: w!("*.exe"),
    }];
    // SAFETY: 对话框接口由本栈帧的智能句柄持有、随作用域结束 `Release`；
    // `SIGDN_FILESYSPATH` 返回的 `PWSTR` 立即由 `take_pwstr_string` 拷成 `String` 并释放。
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = dialog.SetOptions(FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        let _ = dialog.SetFileTypes(&filter);
        let _ = dialog.SetTitle(w!("选择要排除的应用"));
        if dialog.Show(Some(owner)).is_err() {
            return None;
        }
        let item: IShellItem = dialog.GetResult().ok()?;
        let ptr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        Some(PathBuf::from(p::take_pwstr_string(ptr)))
    }
}
