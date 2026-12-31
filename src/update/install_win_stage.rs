//! 更新包暂存：把解压产物复制到工作目录下的 `payload`。
//! 暂存放在临时工作目录，安装目录旁不留任何 `.rust-fancyzones-*` 中间目录。

use std::path::{Path, PathBuf};

/// 复制解压产物到 `workdir\payload` 并校验必需的 exe；失败清理暂存并返回原因。
pub(super) fn stage(extracted: &Path, workdir: &Path) -> Result<PathBuf, String> {
    let payload = workdir.join("payload");
    let _ = std::fs::remove_dir_all(&payload);
    if let Err(err) = copy_dir(extracted, &payload) {
        let _ = std::fs::remove_dir_all(&payload);
        return Err(err);
    }
    if !payload.join("rust-fancyzones.exe").is_file() {
        let _ = std::fs::remove_dir_all(&payload);
        return Err("更新包缺少 rust-fancyzones.exe".into());
    }
    Ok(payload)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("创建目录失败：{e}"))?;
    let entries = std::fs::read_dir(from).map_err(|e| format!("读取更新包失败：{e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("读取更新包条目失败：{e}"))?;
        let src = entry.path();
        let dst = to.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|e| format!("读取条目类型失败：{e}"))?;
        if file_type.is_dir() {
            copy_dir(&src, &dst)?;
        } else if file_type.is_file() {
            std::fs::copy(&src, &dst).map_err(|e| format!("复制 {} 失败：{e}", src.display()))?;
        }
    }
    Ok(())
}
