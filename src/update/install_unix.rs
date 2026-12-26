//! macOS/Linux 安装：用原子 rename 替换当前可执行文件（运行中的旧 inode 不受影响）。

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::UpdateInfo;

pub fn apply(_info: &UpdateInfo, extracted: &Path) -> Result<(), String> {
    let src = extracted.join("fancyzones-tray");
    if !src.is_file() {
        return Err("更新包缺少 fancyzones-tray".into());
    }
    let current = std::env::current_exe().map_err(|e| format!("无法获取当前程序路径：{e}"))?;
    let target = std::fs::canonicalize(&current).unwrap_or(current);
    let parent = target
        .parent()
        .ok_or_else(|| "无法获取程序目录".to_string())?;
    let tmp = parent.join(format!(".fancyzones-tray-new-{}", std::process::id()));
    std::fs::copy(&src, &tmp).map_err(|e| format!("写入更新文件失败：{e}"))?;
    if let Err(e) = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("设置可执行权限失败：{e}"));
    }
    if let Err(e) = std::fs::rename(&tmp, &target) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("替换可执行文件失败：{e}"));
    }
    Ok(())
}
