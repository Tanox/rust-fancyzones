//! 更新相关命令行：`--check-update` / `--update`（Windows 另含更新助手
//! `--apply-update`，由 `install_win` 在退出后调用）。

use std::path::PathBuf;

use crate::platform::out;

use super::{CheckResult, Stage, Version, CANCELLED};

pub fn run(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|a| a == flag);

    #[cfg(windows)]
    if has("--apply-update") {
        let code = super::install_win::helper_main(args);
        std::process::exit(code);
    }

    if has("--check-update") {
        match super::check() {
            Ok(CheckResult::UpToDate { current }) => {
                out(&format!("当前已是最新版本 {current}。\n"));
            }
            Ok(CheckResult::Available(info)) => {
                out(&format!(
                    "发现新版本 {}（当前 {}）\n",
                    info.release.version,
                    Version::current()
                ));
                out(&format!(
                    "更新包：{}（{} 字节）\n",
                    info.asset.name, info.asset.size
                ));
                if !info.release.html_url.is_empty() {
                    out(&format!("发布页：{}\n", info.release.html_url));
                }
            }
            Err(err) => out(&format!("检查更新失败：{err}\n")),
        }
        return true;
    }

    if has("--update") {
        run_update();
        return true;
    }

    false
}

fn run_update() {
    let info = match super::check() {
        Ok(CheckResult::UpToDate { current }) => {
            out(&format!("当前已是最新版本 {current}。\n"));
            return;
        }
        Ok(CheckResult::Available(info)) => *info,
        Err(err) => {
            out(&format!("检查更新失败：{err}\n"));
            return;
        }
    };

    let workdir = super::new_workdir();
    let mut stage_seen = 0u8;
    let mut last_pct = 0u64;
    let mut progress = |stage: Stage, done: u64, total: u64| -> bool {
        let phase = stage as u8;
        if phase != stage_seen {
            stage_seen = phase;
            match stage {
                Stage::Download => {
                    out(&format!(
                        "正在下载 {}（{} 字节）…\n",
                        info.asset.name, info.asset.size
                    ));
                }
                Stage::Verify => out("正在校验更新包…\n"),
                Stage::Extract => out("正在解压更新包…\n"),
            }
        }
        if stage == Stage::Download && total > 0 {
            let pct = done.saturating_mul(100) / total;
            if pct >= last_pct + 25 || pct == 100 {
                last_pct = pct / 25 * 25;
                out(&format!("  下载进度 {pct}%\n"));
            }
        }
        true
    };

    let extracted = match super::prepare(&info, &workdir, &mut progress) {
        Ok(dir) => dir,
        Err(err) => {
            let _ = std::fs::remove_dir_all(&workdir);
            if err == CANCELLED {
                out("已取消更新。\n");
            } else {
                out(&format!("更新失败：{err}\n"));
            }
            return;
        }
    };

    apply(info, extracted, workdir);
}

fn apply(info: super::UpdateInfo, extracted: PathBuf, workdir: PathBuf) {
    #[cfg(windows)]
    {
        match super::install_win::apply(&info, &extracted, &workdir) {
            Ok(()) => out("更新包已就绪，正在重启托盘完成更新…\n"),
            Err(err) => {
                let _ = std::fs::remove_dir_all(&workdir);
                out(&format!("更新失败：{err}\n"));
            }
        }
    }
    #[cfg(not(windows))]
    {
        match super::install_unix::apply(&info, &extracted) {
            Ok(()) => {
                let _ = std::fs::remove_dir_all(&workdir);
                out(&format!(
                    "已更新到 {}，请重新运行程序。\n",
                    info.release.version
                ));
            }
            Err(err) => {
                let _ = std::fs::remove_dir_all(&workdir);
                out(&format!("更新失败：{err}\n"));
            }
        }
    }
}
