//! 更新相关命令行：`--check-update` / `--update`（Windows 更新助手
//! `--apply-update` 由 `entry` 在单实例检查前直接分发）。

use std::path::PathBuf;

use crate::platform::out;

use super::{CheckResult, Stage, Version, CANCELLED};

/// 已是最新版本时的远端补充说明：低于当前版本时说明远端尚未发布新版。
fn up_to_date_detail(current: &Version, remote: Option<Version>) -> String {
    match remote {
        Some(r) if r < *current => format!("（远端最新发布 {r} 低于当前版本，尚未发布新版）"),
        Some(r) => format!("（远端最新稳定版 {r} 不高于当前版本）"),
        None => String::new(),
    }
}

pub fn run(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--check-update") {
        match super::check() {
            Ok(CheckResult::UpToDate { current, remote }) => {
                let detail = up_to_date_detail(&current, remote);
                out(&format!("当前已是最新版本 {current}{detail}。\n"));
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
        Ok(CheckResult::UpToDate { current, remote }) => {
            let detail = up_to_date_detail(&current, remote);
            out(&format!("当前已是最新版本 {current}{detail}。\n"));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ver(text: &str) -> Version {
        Version::parse(text).expect("合法版本号")
    }

    #[test]
    fn up_to_date_detail_covers_older_equal_and_missing_remote() {
        assert_eq!(
            up_to_date_detail(&ver("2.0.127"), Some(ver("2.0.80"))),
            "（远端最新发布 2.0.80 低于当前版本，尚未发布新版）"
        );
        assert_eq!(
            up_to_date_detail(&ver("2.0.127"), Some(ver("2.0.127"))),
            "（远端最新稳定版 2.0.127 不高于当前版本）"
        );
        assert_eq!(up_to_date_detail(&ver("2.0.127"), None), "");
    }
}
