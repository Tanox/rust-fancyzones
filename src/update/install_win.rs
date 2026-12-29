//! Windows 安装：完整独立版目录替换。
//! 当前进程退出后由临时目录里的更新助手完成目录交换并重启托盘（进程自身文件被锁，
//! 且本体与编辑器 DLL 也需要在退出后替换）。

use std::os::windows::process::CommandExt;
use std::path::Path;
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
    if !app_dir.join("rust-fancyzones.exe").is_file() {
        return Err("当前目录不是 rust-fancyzones运行目录，无法应用完整更新包。".into());
    }
    let parent = app_dir
        .parent()
        .ok_or_else(|| "无法获取程序上级目录".to_string())?;
    let pid = std::process::id();
    let new_dir = parent.join(format!(".rust-fancyzones-new-{pid}"));
    if new_dir.exists() {
        let _ = std::fs::remove_dir_all(&new_dir);
    }
    if let Err(err) = copy_dir(extracted, &new_dir) {
        let _ = std::fs::remove_dir_all(&new_dir);
        return Err(err);
    }
    if !new_dir.join("rust-fancyzones.exe").is_file() {
        let _ = std::fs::remove_dir_all(&new_dir);
        return Err("更新包缺少 rust-fancyzones.exe".into());
    }

    let helper_dir = workdir.join("helper");
    std::fs::create_dir_all(&helper_dir).map_err(|e| format!("无法创建更新助手目录：{e}"))?;
    let helper = helper_dir.join("rust-fancyzones-update.exe");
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
            let _ = std::fs::remove_dir_all(&helper_dir);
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

#[path = "helper_args.rs"]
mod helper_args;
use helper_args::{parse_helper_args, HelperArgs};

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
        // 单 exe 下本体与编辑器与托盘同名，按各自窗口类识别并结束
        crate::platform::kill_class_in_dir(crate::role::CORE_WINDOW_CLASS, &app_dir);
        crate::platform::kill_class_in_dir(crate::role::EDITOR_WINDOW_CLASS, &app_dir);
        crate::platform::kill_in_dir("PowerToys.FancyZonesEditor", &app_dir);
        std::thread::sleep(Duration::from_millis(250));
    }

    let Some(parent) = app_dir.parent().map(Path::to_path_buf) else {
        return 3;
    };
    let backup = parent.join(format!(".rust-fancyzones-old-{old_pid}"));
    let _ = std::fs::remove_dir_all(&backup);
    if std::fs::rename(&app_dir, &backup).is_err() {
        launch(&app_dir.join("rust-fancyzones.exe"), &app_dir);
        return 4;
    }
    if std::fs::rename(&new_dir, &app_dir).is_err() {
        if std::fs::rename(&backup, &app_dir).is_ok() {
            launch(&app_dir.join("rust-fancyzones.exe"), &app_dir);
            return 5;
        }
        // 回滚也失败：保留 backup 与 new_dir 供排障，不再启动
        return 7;
    }

    let exe = app_dir.join("rust-fancyzones.exe");
    match Command::new(&exe).current_dir(&app_dir).spawn() {
        Ok(_) => {
            let _ = std::fs::remove_dir_all(&backup);
            let _ = std::fs::remove_dir_all(&workdir);
            0
        }
        Err(_) => {
            let failed = parent.join(format!(".rust-fancyzones-failed-{old_pid}"));
            // 回滚失败时保留失败现场（failed / backup），供排障
            let restored = std::fs::rename(&app_dir, &failed).is_ok()
                && std::fs::rename(&backup, &app_dir).is_ok();
            if restored {
                launch(&exe, &app_dir);
                6
            } else {
                7
            }
        }
    }
}

fn wait_pid_exit(pid: u32, timeout: Duration) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
    };
    let timeout_ms = timeout.as_millis().min(u32::MAX as u128) as u32;
    unsafe {
        // 用真实进程句柄等待退出，避免按进程名快照误判（快照失败/PID 复用）
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(handle, timeout_ms);
            let _ = CloseHandle(handle);
            return;
        }
    }
    // 打不开句柄（权限不足或进程已退出）时回退轮询
    let start = Instant::now();
    while start.elapsed() < timeout {
        if !crate::platform::pids_by_name("rust-fancyzones").contains(&pid) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn launch(exe: &Path, dir: &Path) {
    let _ = Command::new(exe).current_dir(dir).spawn();
}

#[cfg(test)]
#[path = "install_win_tests.rs"]
mod tests;
