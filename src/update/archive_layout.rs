//! 更新包顶层目录归一化：兼容「归档内嵌套顶层目录」（v2.0.81 起固定名 `rust-fancyzones/`，v2.0.75 起为同名目录）与旧版平铺归档。

use std::path::Path;

use super::archive::validate_payload;

/// 把解压目录归一化为平铺负载目录（程序文件直接位于 `root` 下，供安装/助手直接复制）。
/// 旧版平铺归档保持原样；只有一个顶层目录的新版归档先校验该子目录，再把其内容上移。
pub(super) fn normalize_payload_layout(root: &Path) -> Result<(), String> {
    let flat = validate_payload(root);
    if flat.is_ok() {
        return Ok(());
    }
    let entries = std::fs::read_dir(root)
        .map_err(|e| format!("读取解压目录失败：{e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("读取解压目录条目失败：{e}"))?;
    if entries.len() != 1 {
        return flat;
    }
    let top = entries[0].path();
    if !top.is_dir() {
        return flat;
    }
    validate_payload(&top)?;
    // 顶层目录固定名可能与内部二进制同名（rust-fancyzones/rust-fancyzones），先改名再上移子项
    let staged = root.join(".fz-top");
    std::fs::rename(&top, &staged).map_err(|e| format!("整理更新包目录失败：{e}"))?;
    let children = std::fs::read_dir(&staged)
        .map_err(|e| format!("读取更新包顶层条目失败：{e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("读取更新包顶层条目失败：{e}"))?;
    for child in children {
        let target = root.join(child.file_name());
        std::fs::rename(child.path(), &target).map_err(|e| format!("整理更新包目录失败：{e}"))?;
    }
    std::fs::remove_dir(&staged).map_err(|e| format!("清理更新包顶层目录失败：{e}"))?;
    validate_payload(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [&str; 2] = ["rust-fancyzones.exe", "rust-fancyzones"];

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("fz-layout-{tag}-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_files(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        for name in FILES {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
    }

    #[test]
    fn nested_top_directory_is_flattened() {
        let root = temp_root("nested");
        let top = root.join("rust-fancyzones");
        write_files(&top);
        normalize_payload_layout(&root).unwrap();
        // 顶层目录同名于内部二进制，归一化后该路径应是文件而不是目录
        assert!(top.is_file());
        assert!(!root.join(".fz-top").exists());
        for name in FILES {
            assert!(root.join(name).is_file(), "缺少 {name}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn flat_archive_is_kept_as_is() {
        let root = temp_root("flat");
        write_files(&root);
        normalize_payload_layout(&root).unwrap();
        for name in FILES {
            assert!(root.join(name).is_file());
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn incomplete_top_directory_is_rejected() {
        let root = temp_root("missing");
        // 单可执行文件版只要求 rust-fancyzones.exe；这里留空目录，验证归一化前先校验过
        let top = root.join("pkg");
        std::fs::create_dir_all(&top).unwrap();
        let err = normalize_payload_layout(&root).unwrap_err();
        assert!(err.contains("缺少必要文件"), "实际错误：{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn multiple_top_entries_are_rejected() {
        let root = temp_root("multi");
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join(FILES[0]), b"x").unwrap();
        let err = normalize_payload_layout(&root).unwrap_err();
        assert!(err.contains("缺少必要文件"), "实际错误：{err}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
