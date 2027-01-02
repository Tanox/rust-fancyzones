//! 开机自启快捷方式：COM IShellLink 创建/读取 Startup\rust-fancyzones.lnk。

use crate::platform::{from_wide, startup_dir, wide};
use windows::core::{Interface, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

pub fn shortcut_path() -> String {
    format!("{}\\rust-fancyzones.lnk", startup_dir())
}

/// 旧版快捷方式文件名（v2.0.77 及更早版本创建）。
const LEGACY_SHORTCUT_NAME: &str = "FancyZones.lnk";

fn legacy_shortcut_path() -> String {
    format!("{}\\{LEGACY_SHORTCUT_NAME}", startup_dir())
}

/// 旧版快捷方式是否由本程序创建：目标文件名必须是旧托盘 `FancyZonesTray.exe`。
fn legacy_target_is_ours(target: &str) -> bool {
    target
        .rsplit(['\\', '/'])
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("FancyZonesTray.exe"))
}

/// 清理旧版 `Startup\FancyZones.lnk`；仅当它指向旧托盘 exe 时删除，避免误删同名手工快捷方式。
/// 返回是否确实删除了旧快捷方式，供托盘启动时迁移自启状态。
pub fn remove_legacy() -> bool {
    let path = legacy_shortcut_path();
    if !std::path::Path::new(&path).exists() {
        return false;
    }
    if !read_target(&path).is_some_and(|target| legacy_target_is_ours(&target)) {
        return false;
    }
    std::fs::remove_file(&path).is_ok()
}

/// 主线程初始化一次；托盘进程活多久 COM 就用多久。
pub fn init_com() {
    // SAFETY: 托盘主线程只调一次 STA 初始化，进程活多久 COM 就用多久，不配对释放；
    // 已初始化（`S_FALSE`）也当成功。
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

fn with_link<T>(f: impl FnOnce(&IShellLinkW, &IPersistFile) -> Option<T>) -> Option<T> {
    // SAFETY: COM 对象由本函数创建、接口句柄由智能指针在本栈帧末尾 `Release`；
    // `cast` 得到的是同一对象的另一接口。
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
    // SAFETY: `path_w` 是本栈帧宽串；输出缓冲 `buf` 固定 1024 个 UTF-16 单元，
    // `GetPath` 长度上限由该缓冲决定，取不到时 `ok()?` 直接返回 None。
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
    let desc_w = wide("rust-fancyzones");

    // SAFETY: 四个宽串（exe / 工作目录 / 图标 / 描述）都是本栈帧局部量，活到 `Save` 返回；
    // 恒等接口 `file` 由 `with_link` 持有。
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

/// 开机自启目标动作：由勾选状态与快捷方式现状决定要做什么。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutostartOp {
    Keep,
    Create,
    Delete,
}

/// 面板与托盘共用：勾选=创建（目标路径不符则重建），取消=存在才删除。
pub fn plan(enabled: bool, exists: bool, target_matches: bool) -> AutostartOp {
    if enabled {
        if exists && target_matches {
            AutostartOp::Keep
        } else {
            AutostartOp::Create
        }
    } else if exists {
        AutostartOp::Delete
    } else {
        AutostartOp::Keep
    }
}

/// 面板与托盘共用：把勾选状态落到快捷方式（唯一事实源），成功返回 true。
pub fn apply(enabled: bool, exe: &str, working_dir: &str) -> bool {
    // 保存自启设置时顺带清掉旧版快捷方式残留
    let _ = remove_legacy();
    let exists = exists();
    let matches = exists
        && read_target(&shortcut_path()).is_some_and(|target| target.eq_ignore_ascii_case(exe));
    match plan(enabled, exists, matches) {
        AutostartOp::Keep => true,
        AutostartOp::Create => create(exe, working_dir),
        AutostartOp::Delete => delete(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_covers_enable_disable_and_moved_install() {
        assert_eq!(plan(true, false, false), AutostartOp::Create);
        assert_eq!(plan(true, true, false), AutostartOp::Create);
        assert_eq!(plan(true, true, true), AutostartOp::Keep);
        assert_eq!(plan(false, true, true), AutostartOp::Delete);
        assert_eq!(plan(false, true, false), AutostartOp::Delete);
        assert_eq!(plan(false, false, false), AutostartOp::Keep);
    }

    #[test]
    fn legacy_target_only_matches_old_tray_exe() {
        assert!(legacy_target_is_ours(
            r"C:\Apps\FancyZones\FancyZonesTray.exe"
        ));
        assert!(legacy_target_is_ours("C:/x/fancyzonesTRAY.EXE"));
        assert!(!legacy_target_is_ours(
            r"C:\Apps\rust-fancyzones\rust-fancyzones.exe"
        ));
        assert!(!legacy_target_is_ours(r"C:\Apps\other.exe"));
        assert!(!legacy_target_is_ours(""));
    }
}
