//! 更新助手参数解析：路径 canonicalize 归一化，`new_dir` / `workdir` 名称与旧进程号绑定，
//! 防止伪造参数让助手替换任意目录或删除任意工作目录。

use std::path::{Path, PathBuf};

pub(super) struct HelperArgs {
    pub(super) old_pid: u32,
    pub(super) app_dir: PathBuf,
    pub(super) new_dir: PathBuf,
    pub(super) workdir: PathBuf,
}

/// 路径归一化：解析符号链接/`..` 并去掉 Windows `\\?\` 扩展前缀。
pub(super) fn canonical_clean(path: &Path) -> Result<PathBuf, String> {
    let canon = std::fs::canonicalize(path).map_err(|_| "更新助手路径无法解析".to_string())?;
    let text = canon.to_string_lossy();
    Ok(match text.strip_prefix(r"\\?\") {
        Some(rest) => PathBuf::from(rest),
        None => canon,
    })
}

/// 路径比较（Windows 盘符与目录大小写不敏感）。
pub(super) fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// 校验更新助手参数：绝对路径、规范化后同名父目录、目录名/工作目录与旧 PID 绑定、必要文件齐全。
pub(super) fn parse_helper_args(args: &[String]) -> Result<HelperArgs, String> {
    if args.len() < 5 {
        return Err("更新助手参数数量不足".into());
    }
    let old_pid = args[1]
        .parse::<u32>()
        .ok()
        .filter(|pid| *pid > 0)
        .ok_or_else(|| "更新助手进程号无效".to_string())?;
    if !Path::new(&args[2]).is_absolute()
        || !Path::new(&args[3]).is_absolute()
        || !Path::new(&args[4]).is_absolute()
    {
        return Err("更新助手路径必须是绝对路径".into());
    }
    let app_dir = canonical_clean(Path::new(&args[2]))?;
    let new_dir = canonical_clean(Path::new(&args[3]))?;
    let workdir = canonical_clean(Path::new(&args[4]))?;
    if !app_dir.is_dir() || !new_dir.is_dir() || !workdir.is_dir() {
        return Err("更新助手目录不存在".into());
    }
    let (Some(app_parent), Some(new_parent)) = (app_dir.parent(), new_dir.parent()) else {
        return Err("程序目录缺少父目录".into());
    };
    if !same_path(app_parent, new_parent) {
        return Err("新目录必须与程序目录位于同一父目录".into());
    }
    if file_name(&new_dir) != format!(".FancyZonesTray-new-{old_pid}") {
        return Err("新目录名与旧进程号不匹配".into());
    }
    if !app_dir.join("FancyZonesCore.exe").is_file()
        || !new_dir.join("FancyZonesTray.exe").is_file()
        || !new_dir.join("FancyZonesCore.exe").is_file()
    {
        return Err("更新助手目录结构不完整".into());
    }
    let temp_root = canonical_clean(&std::env::temp_dir().join("FancyZonesTrayUpdate"))?;
    if workdir
        .parent()
        .map(|p| !same_path(p, &temp_root))
        .unwrap_or(true)
    {
        return Err("更新助手工作目录必须是更新临时根的直接子目录".into());
    }
    if !file_name(&workdir).starts_with(&format!("work-{old_pid}-")) {
        return Err("更新助手工作目录名与旧进程号不匹配".into());
    }
    Ok(HelperArgs {
        old_pid,
        app_dir,
        new_dir,
        workdir,
    })
}
