//! 开机自启快捷方式：COM IShellLink 创建/读取 Startup\FancyZones.lnk。

use crate::platform::{from_wide, startup_dir, wide};
use windows::core::{Interface, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

pub fn shortcut_path() -> String {
    format!("{}\\FancyZones.lnk", startup_dir())
}

/// 主线程初始化一次；托盘进程活多久 COM 就用多久。
pub fn init_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

fn with_link<T>(f: impl FnOnce(&IShellLinkW, &IPersistFile) -> Option<T>) -> Option<T> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        f(&link, &file)
    }
}

pub fn read_target(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    let path_w = wide(path);
    with_link(|link, file| unsafe {
        file.Load(PCWSTR(path_w.as_ptr()), STGM_READ).ok()?;
        let mut buf = [0u16; 1024];
        link.GetPath(&mut buf, std::ptr::null_mut(), 0).ok()?;
        Some(from_wide(&buf))
    })
}

pub fn create(exe: &str, working_dir: &str) -> bool {
    let path = shortcut_path();
    if path.is_empty() || exe.is_empty() {
        return false;
    }
    let path_w = wide(&path);
    let exe_w = wide(exe);
    let dir_w = wide(working_dir);
    let icon_w = wide(&format!("{exe},0"));
    let desc_w = wide("FancyZones");

    with_link(|link, file| unsafe {
        if link.SetPath(PCWSTR(exe_w.as_ptr())).is_err() {
            return Some(false);
        }
        let _ = link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()));
        let _ = link.SetIconLocation(PCWSTR(icon_w.as_ptr()), 0);
        let _ = link.SetDescription(PCWSTR(desc_w.as_ptr()));
        Some(file.Save(PCWSTR(path_w.as_ptr()), true).is_ok())
    })
    .unwrap_or(false)
}

pub fn exists() -> bool {
    let path = shortcut_path();
    !path.is_empty() && std::path::Path::new(&path).exists()
}

pub fn delete() -> bool {
    let path = shortcut_path();
    !path.is_empty() && std::fs::remove_file(&path).is_ok()
}
