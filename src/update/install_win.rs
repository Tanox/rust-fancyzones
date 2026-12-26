//! Windows 安装：完整独立版目录替换。
//! 当前进程退出后由临时目录里的更新助手完成目录交换并重启托盘（进程自身文件被锁，
//! 且本体与编辑器 DLL 也需要在退出后替换）。

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use super::UpdateInfo;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;

pub fn apply(_info: &UpdateInfo, extracted: &Path, workdir: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| format!("无法获取当前程序路径：{e}"))?;
    let app_dir = current
        .parent()
        .ok_or_else(|| "无法获取程序目录".to_string())?;
    if !app_dir.join("FancyZonesCore.exe").is_file() {
        return Err("当前目录不是 FancyZones 独立版运行目录，无法应用完整更新包。".into());
    }
    let parent = app_dir
        .parent()
        .ok_or_else(|| "无法获取程序上级目录".to_string())?;
    let pid = std::process::id();
    let new_dir = parent.join(format!(".FancyZonesTray-new-{pid}"));
    if new_dir.exists() {
        let _ = std::fs::remove_dir_all(&new_dir);
    }
    if let Err(err) = copy_dir(extracted, &new_dir) {
        let _ = std::fs::remove_dir_all(&new_dir);
        return Err(err);
    }
    if !new_dir.join("FancyZonesTray.exe").is_file() {
        let _ = std::fs::remove_dir_all(&new_dir);
        return Err("更新包缺少 FancyZonesTray.exe".into());
    }

    let helper_dir = workdir.join("helper");
    std::fs::create_dir_all(&helper_dir).map_err(|e| format!("无法创建更新助手目录：{e}"))?;
    let helper = helper_dir.join("FancyZonesTrayUpdate.exe");
    std::fs::copy(&current, &helper).map_err(|e| {
        let _ = std::fs::remove_dir_all(&new_dir);
        format!("无法复制更新助手：{e}")
    })?;

    let spawned = Command::new(&helper)
        .arg("--apply-update")
        .arg(pid.to_string())
        .arg(app_dir)
        .arg(&new_dir)
        .arg(workdir)
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn();
    match spawned {
        Ok(_) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&new_dir);
            Err(format!("无法启动更新助手：{e}"))
        }
    }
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

struct HelperArgs {
    old_pid: u32,
    app_dir: PathBuf,
    new_dir: PathBuf,
    workdir: PathBuf,
}

/// 校验更新助手参数：绝对路径、目录结构、新目录与旧目录同级、工作目录在更新临时根下。
fn parse_helper_args(args: &[String]) -> Result<HelperArgs, String> {
    if args.len() < 5 {
        return Err("更新助手参数数量不足".into());
    }
    let old_pid = args[1]
        .parse::<u32>()
        .ok()
        .filter(|pid| *pid > 0)
        .ok_or_else(|| "更新助手进程号无效".to_string())?;
    let app_dir = PathBuf::from(&args[2]);
    let new_dir = PathBuf::from(&args[3]);
    let workdir = PathBuf::from(&args[4]);
    if !app_dir.is_absolute() || !new_dir.is_absolute() || !workdir.is_absolute() {
        return Err("更新助手路径必须是绝对路径".into());
    }
    if !app_dir.is_dir() || !new_dir.is_dir() || !workdir.is_dir() {
        return Err("更新助手目录不存在".into());
    }
    if app_dir.parent().is_none() || app_dir.parent() != new_dir.parent() {
        return Err("新目录必须与程序目录位于同一父目录".into());
    }
    if !app_dir.join("FancyZonesCore.exe").is_file()
        || !new_dir.join("FancyZonesTray.exe").is_file()
        || !new_dir.join("FancyZonesCore.exe").is_file()
    {
        return Err("更新助手目录结构不完整".into());
    }
    let temp_root = std::env::temp_dir().join("FancyZonesTrayUpdate");
    if !workdir.starts_with(&temp_root) {
        return Err("更新助手工作目录不在更新临时目录内".into());
    }
    Ok(HelperArgs {
        old_pid,
        app_dir,
        new_dir,
        workdir,
    })
}

/// 更新助手入口（`--apply-update <旧 pid> <app 目录> <新目录> <工作目录>`）。
pub fn helper_main(args: &[String]) -> i32 {
    let HelperArgs {
        old_pid,
        app_dir,
        new_dir,
        workdir,
    } = match parse_helper_args(args) {
        Ok(parsed) => parsed,
        Err(_) => return 2,
    };

    wait_pid_exit(old_pid, Duration::from_secs(15));
    std::thread::sleep(Duration::from_millis(200));
    for _ in 0..2 {
        crate::platform::kill_by_name("FancyZonesCore");
        crate::platform::kill_by_name("PowerToys.FancyZonesEditor");
        std::thread::sleep(Duration::from_millis(250));
    }

    let Some(parent) = app_dir.parent().map(Path::to_path_buf) else {
        return 3;
    };
    let backup = parent.join(format!(".FancyZonesTray-old-{old_pid}"));
    let _ = std::fs::remove_dir_all(&backup);
    if std::fs::rename(&app_dir, &backup).is_err() {
        launch(&app_dir.join("FancyZonesTray.exe"), &app_dir);
        return 4;
    }
    if std::fs::rename(&new_dir, &app_dir).is_err() {
        let _ = std::fs::rename(&backup, &app_dir);
        launch(&app_dir.join("FancyZonesTray.exe"), &app_dir);
        return 5;
    }

    let exe = app_dir.join("FancyZonesTray.exe");
    match Command::new(&exe).current_dir(&app_dir).spawn() {
        Ok(_) => {
            let _ = std::fs::remove_dir_all(&backup);
            let _ = std::fs::remove_dir_all(&workdir);
            0
        }
        Err(_) => {
            let failed = parent.join(format!(".FancyZonesTray-failed-{old_pid}"));
            let _ = std::fs::rename(&app_dir, &failed);
            let _ = std::fs::rename(&backup, &app_dir);
            launch(&exe, &app_dir);
            let _ = std::fs::remove_dir_all(&failed);
            6
        }
    }
}

fn wait_pid_exit(pid: u32, timeout: Duration) {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if !crate::platform::pids_by_name("FancyZonesTray").contains(&pid) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn launch(exe: &Path, dir: &Path) {
    let _ = Command::new(exe).current_dir(dir).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir()
            .join("FancyZonesTrayUpdate")
            .join(format!("helper-{tag}-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(root.join("new")).unwrap();
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::write(root.join("new").join("FancyZonesTray.exe"), b"tray").unwrap();
        std::fs::write(root.join("new").join("FancyZonesCore.exe"), b"core").unwrap();
        std::fs::write(root.join("app").join("FancyZonesCore.exe"), b"core").unwrap();
        root
    }

    fn args_for(root: &Path) -> Vec<String> {
        vec![
            "FancyZonesTray.exe".into(),
            "1234".into(),
            root.join("app").to_string_lossy().into_owned(),
            root.join("new").to_string_lossy().into_owned(),
            root.to_string_lossy().into_owned(),
        ]
    }

    #[test]
    fn helper_args_are_validated() {
        let root = temp_root("args");
        let args = args_for(&root);
        let parsed = parse_helper_args(&args).unwrap();
        assert_eq!(parsed.old_pid, 1234);
        assert_eq!(parsed.new_dir, root.join("new"));

        assert!(parse_helper_args(&args[..4]).is_err());
        let mut bad_pid = args.clone();
        bad_pid[1] = "0".into();
        assert!(parse_helper_args(&bad_pid).is_err());
        let mut bad_pid_text = args.clone();
        bad_pid_text[1] = "abc".into();
        assert!(parse_helper_args(&bad_pid_text).is_err());

        let mut missing_new = args.clone();
        missing_new[3] = root.join("missing").to_string_lossy().into_owned();
        assert!(parse_helper_args(&missing_new).is_err());

        let mut outside = args.clone();
        outside[4] = std::env::temp_dir().to_string_lossy().into_owned();
        assert!(parse_helper_args(&outside).is_err());

        let _ = std::fs::remove_dir_all(&root);
    }
}
