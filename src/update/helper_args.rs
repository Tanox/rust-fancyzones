//! 更新助手参数解析：路径 canonicalize 归一化；新版目录固定为工作目录下的 `payload`，
//! 工作目录必须是更新临时根的直接子目录且名字与旧进程号绑定，
//! 防止伪造参数让助手覆盖任意目录或删除任意工作目录。

use std::path::{Path, PathBuf};

use crate::platform::{same_path, strip_verbatim};

pub(super) struct HelperArgs {
    pub(super) old_pid: u32,
    pub(super) app_dir: PathBuf,
    pub(super) new_dir: PathBuf,
    pub(super) workdir: PathBuf,
}

/// 路径归一化：解析符号链接/`..` 并去掉 Windows `\\?\` 扩展前缀。
pub(super) fn canonical_clean(path: &Path) -> Result<PathBuf, String> {
    let canon = std::fs::canonicalize(path).map_err(|_| "更新助手路径无法解析".to_string())?;
    Ok(strip_verbatim(canon))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// 校验更新助手参数：绝对路径、工作目录位置与名字绑定旧 PID、新版目录固定为 `payload`。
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
    let temp_root = canonical_clean(&std::env::temp_dir().join("rust-fancyzones-update"))?;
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
    if !same_path(&new_dir, &canonical_clean(&workdir.join("payload"))?) {
        return Err("新版目录必须是工作目录下的 payload".into());
    }
    if !app_dir.join("rust-fancyzones.exe").is_file()
        || !new_dir.join("rust-fancyzones.exe").is_file()
    {
        return Err("更新助手目录结构不完整".into());
    }
    Ok(HelperArgs {
        old_pid,
        app_dir,
        new_dir,
        workdir,
    })
}
