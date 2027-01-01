//! Windows 安装：确认更新后原地覆盖当前安装目录。
//! 托盘退出后由临时目录里的更新助手等待旧进程结束、结束同目录本体/编辑器，
//! 再把暂存的新版文件逐个覆盖进安装目录并重启托盘；覆盖失败按备份回滚，
//! 旧版照常启动并把失败原因留给重启后的托盘提示。

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::UpdateInfo;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;

#[path = "helper_args.rs"]
mod helper_args;
#[path = "install_win_overwrite.rs"]
mod overwrite;
#[path = "install_win_stage.rs"]
mod stage;
#[path = "install_win_sweep.rs"]
mod sweep;
#[path = "install_win_wait.rs"]
mod wait;
use helper_args::{parse_helper_args, HelperArgs};

/// 单文件三角色的进程名（不含扩展名）：覆盖前要确认安装目录里不再有它。
const EXE_STEM: &str = "rust-fancyzones";

/// 下载收尾：把新版暂存到工作目录、放好更新助手并以 `--apply-update` 拉起，随后托盘退出。
pub fn apply(_info: &UpdateInfo, extracted: &Path, workdir: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| format!("无法获取当前程序路径：{e}"))?;
    let app_dir = current
        .parent()
        .ok_or_else(|| "无法获取程序目录".to_string())?;
    if !app_dir.join("rust-fancyzones.exe").is_file() {
        return Err("当前目录不是 rust-fancyzones运行目录，无法应用完整更新包。".into());
    }
    let payload = stage::stage(extracted, workdir)?;
    let helper_dir = workdir.join("helper");
    let helper = helper_dir.join("rust-fancyzones-update.exe");
    let prepared = std::fs::create_dir_all(&helper_dir)
        .map_err(|e| format!("无法创建更新助手目录：{e}"))
        .and_then(|_| {
            std::fs::copy(&current, &helper).map_err(|e| format!("无法复制更新助手：{e}"))
        });
    if let Err(err) = prepared {
        let _ = std::fs::remove_dir_all(&payload);
        let _ = std::fs::remove_dir_all(&helper_dir);
        return Err(err);
    }

    let spawned = Command::new(&helper)
        .arg("--apply-update")
        .arg(std::process::id().to_string())
        .arg(app_dir)
        .arg(&payload)
        .arg(workdir)
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn();
    match spawned {
        Ok(_) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&payload);
            let _ = std::fs::remove_dir_all(&helper_dir);
            Err(format!("无法启动更新助手：{e}"))
        }
    }
}

/// 更新助手入口（`--apply-update <旧 pid> <app 目录> <新版目录> <工作目录>`）。
/// 返回码：0 成功、2 参数非法、4 覆盖失败已回滚、5 新版无法启动已回滚。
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
    super::apply_result::clear();
    let stuck = stop_old_instances(old_pid, &app_dir);

    let backup = workdir.join("backup");
    let exe = app_dir.join("rust-fancyzones.exe");
    if let Err(err) = overwrite::apply(&app_dir, &new_dir, &backup) {
        // 已按备份回滚，旧版仍是完整可运行状态；回滚不完整或旧版起不来都并入同一份回执
        let mut msg = err;
        if !stuck.is_empty() {
            msg.push_str(&format!(
                "；安装目录内仍有进程未退出（pid {}）",
                join_pids(&stuck)
            ));
        }
        if !launch(&exe, &app_dir) {
            msg.push_str("；旧版重启失败");
        }
        super::apply_result::write_failure(&msg);
        return 4;
    }
    // 被占用而挪开的旧映像只有等它退出后才能删，删不掉的那份留给下次启动清理
    sweep::sweep(&app_dir);
    match Command::new(&exe).current_dir(&app_dir).spawn() {
        Ok(_) => {
            // 先删暂存与备份，再删工作目录（助手自身 exe 仍被占用，遗留的空目录由过期清理兜底）
            let _ = std::fs::remove_dir_all(&new_dir);
            let _ = std::fs::remove_dir_all(&backup);
            let _ = std::fs::remove_dir_all(&workdir);
            0
        }
        Err(err) => {
            // 新版起不来：按备份还原后重启旧版，并把回滚/重启失败一并留给用户看
            let mut msg = format!("新版无法启动：{err}");
            if let Err(rollback) = overwrite::revert(&app_dir, &new_dir, &backup) {
                msg.push_str(&format!("；{rollback}"));
            }
            if !launch(&exe, &app_dir) {
                msg.push_str("；旧版重启失败");
            }
            super::apply_result::write_failure(&msg);
            5
        }
    }
}

/// 等待旧托盘退出并结束同目录的本体/编辑器，返回仍活着的进程号（空表示目录已干净）。
/// 先按窗口类精确定位；窗口没建起来（本体初始化失败、编辑器刚拉起）的实例查不到窗口类，
/// 但它锁着的还是同一个 exe，所以最后按「映像位于安装目录」兜底结束并复查。
fn stop_old_instances(old_pid: u32, app_dir: &Path) -> Vec<u32> {
    wait::wait_pid_exit(old_pid, Duration::from_secs(15));
    std::thread::sleep(Duration::from_millis(200));
    crate::platform::kill_class_in_dir(crate::role::CORE_WINDOW_CLASS, app_dir);
    crate::platform::kill_class_in_dir(crate::role::EDITOR_WINDOW_CLASS, app_dir);
    crate::platform::kill_in_dir("PowerToys.FancyZonesEditor", app_dir);
    wait::stop_dir_processes(app_dir, EXE_STEM, Duration::from_secs(6))
}

/// 把残留进程号拼成回执文案里的一段。
fn join_pids(pids: &[u32]) -> String {
    pids.iter()
        .map(|pid| pid.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// 启动后清理安装目录里遗留的 `.fznew` / `.fzold*` 中间文件（旧映像退出后就能删）。
pub fn sweep_app_leftovers() {
    let Ok(current) = std::env::current_exe() else {
        return;
    };
    if let Some(dir) = current.parent() {
        sweep::sweep(dir);
    }
}

/// 拉起程序；返回是否成功（失败信息由调用方并入回执文案）。
fn launch(exe: &Path, dir: &Path) -> bool {
    Command::new(exe).current_dir(dir).spawn().is_ok()
}

#[cfg(test)]
#[path = "install_win_tests.rs"]
mod tests;
