//! 备份/恢复的系统文件对话框：复用已启用的 Win32 Shell COM 接口，无新增依赖。
//! COM apartment 与 `PWSTR` 均按 RAII 口径释放；调用方须持有 `ModalGuard`。

use std::fs;
use std::path::{Path, PathBuf};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, S_OK};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, FileSaveDialog, IFileOpenDialog, IFileSaveDialog, IShellItem,
    SHCreateItemFromParsingName, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT,
    FOS_PATHMUSTEXIST, SIGDN_FILESYSPATH,
};

use crate::backup_export;
use crate::platform as p;

/// `save=true` 打开另存对话框，`save=false` 打开选择备份文件对话框；调用方须持有 ModalGuard。
pub(super) fn pick_path(save: bool, owner: HWND) -> Option<PathBuf> {
    let dir = backup_export::backup_dir();
    let _ = fs::create_dir_all(&dir);
    // 仅 S_OK 表示本调用初始化了 apartment；S_FALSE 表示线程已初始化，不得配对释放
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let owns_apartment = hr == S_OK;
    let picked = pick_path_inner(save, owner, &dir);
    if owns_apartment {
        unsafe { CoUninitialize() };
    }
    picked
}

fn pick_path_inner(save: bool, owner: HWND, dir: &Path) -> Option<PathBuf> {
    let path_w = p::wide(&dir.to_string_lossy());
    let name = p::wide(&backup_export::default_name());
    let filter = [COMDLG_FILTERSPEC {
        pszName: w!("JSON (*.json)"),
        pszSpec: w!("*.json"),
    }];
    unsafe {
        let folder: Option<IShellItem> =
            SHCreateItemFromParsingName(PCWSTR(path_w.as_ptr()), None).ok();
        let item = if save {
            let d: IFileSaveDialog =
                CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let _ = d.SetOptions(FOS_OVERWRITEPROMPT | FOS_PATHMUSTEXIST | FOS_FORCEFILESYSTEM);
            if let Some(f) = &folder {
                let _ = d.SetDefaultFolder(f);
            }
            let _ = d.SetFileName(PCWSTR(name.as_ptr()));
            let _ = d.SetFileTypes(&filter);
            if d.Show(Some(owner)).is_err() {
                return None;
            }
            d.GetResult().ok()?
        } else {
            let d: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let _ = d.SetOptions(FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
            if let Some(f) = &folder {
                let _ = d.SetDefaultFolder(f);
            }
            let _ = d.SetFileTypes(&filter);
            if d.Show(Some(owner)).is_err() {
                return None;
            }
            d.GetResult().ok()?
        };
        let ptr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        Some(PathBuf::from(p::take_pwstr_string(ptr)))
    }
}
