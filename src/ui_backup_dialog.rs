//! 备份/恢复的系统文件对话框：复用已启用的 Win32 Shell COM 接口，无新增依赖。

use std::fs;
use std::path::PathBuf;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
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
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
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
        Some(PathBuf::from(p::pwstr_to_string(
            item.GetDisplayName(SIGDN_FILESYSPATH).ok()?,
        )))
    }
}
