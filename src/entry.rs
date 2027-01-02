//! 单二进制入口：按 `role` 分发托盘 / 本体 / 布局编辑器，托盘含命令行、更新助手、
//! 单实例互斥量与启动流程。

/// 程序唯一入口：首个参数为 `--core`/`--editor` 时分发到本体/编辑器，否则走托盘。
pub fn run_tray() {
    // 三角色共享入口：托盘、本体、编辑器统一安装 panic 落盘钩子（release panic=abort 仍生效）
    crate::panic_hook::install();
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();
    let (role, rest) = crate::role::split(&args);

    #[cfg(windows)]
    match role {
        crate::role::Role::Core => std::process::exit(crate::fzcore::app::run(rest)),
        crate::role::Role::Editor => std::process::exit(crate::editor::run(rest)),
        crate::role::Role::Tray => windows_entry(&args),
    }
    #[cfg(not(windows))]
    match role {
        crate::role::Role::Core => println!("rust-fancyzones-core is only available on Windows"),
        crate::role::Role::Editor => {
            println!("rust-fancyzones-editor is only available on Windows")
        }
        crate::role::Role::Tray => crate::cross_platform::run(&args),
    }
    #[cfg(not(windows))]
    let _ = rest;
}

/// 本次启动是否带 `--settings`（首次启动直接开面板；已有实例在跑时转发给运行中的托盘）。
#[cfg(windows)]
fn settings_requested(args: &[String]) -> bool {
    args.iter().any(|a| a == "--settings")
}

#[cfg(windows)]
fn windows_entry(args: &[String]) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::*;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::Controls::{
        InitCommonControlsEx, ICC_LISTVIEW_CLASSES, ICC_PROGRESS_CLASS, ICC_STANDARD_CLASSES,
        ICC_TAB_CLASSES, ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX,
    };

    use crate::{cli, platform, shortcut, tray, update};

    // 更新助手必须在单实例互斥量之前处理：旧托盘此时还活着，不能因互斥量直接退出
    if args.iter().any(|a| a == "--apply-update") {
        platform::setup_console();
        std::process::exit(update::install_win::helper_main(args));
    }

    // 托盘角色也认 --version：三个角色统一由同一枚 exe 回答版本
    if args.iter().any(|a| a == "--version") {
        platform::setup_console();
        platform::out(&format!("rust-fancyzones {}\n", env!("CARGO_PKG_VERSION")));
        return;
    }

    if args.iter().any(|a| a.starts_with("--")) {
        // GUI 子系统进程从命令行调用时要挂到父进程控制台才看得见输出
        platform::setup_console();
        if cli::run(args) {
            return;
        }
        // 未知 `--` 参数不得静默拉起托盘 GUI
        if let Some(bad) = args
            .iter()
            .find(|a| a.starts_with("--") && *a != "--settings")
        {
            platform::out(&format!(
                "未知参数: {bad}\n支持：--version / --get / --set / --sethotkey / --layouts / --monitors / --apply-layout / --restore-applied / --path / --check-update / --update / --settings\n"
            ));
            return;
        }
    }

    // SAFETY: 互斥量名宽串是本栈帧局部量、活到调用返回；`GetLastError` 紧跟 `CreateMutexW`
    // 读取才有效（同一线程、无其它系统调用插入），句柄有意不关（进程内活到退出）。
    unsafe {
        let name = platform::wide("Local\\rust-fancyzones_SingleInstance");
        match CreateMutexW(None, true, PCWSTR(name.as_ptr())) {
            Ok(handle) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    // 已有实例在跑：带 --settings 时让运行中的托盘打开设置面板，而不是静默退出
                    if settings_requested(args) {
                        tray::request_open_settings();
                    }
                    return;
                }
                let _mutex = handle; // 句柄要活到进程结束，故意不关
            }
            Err(_) => return,
        }

        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES
                | ICC_WIN95_CLASSES
                | ICC_LISTVIEW_CLASSES
                | ICC_PROGRESS_CLASS
                | ICC_TAB_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);
    }

    shortcut::init_com();
    tray::run(settings_requested(args));
}

#[cfg(all(test, windows))]
mod tests {
    use super::settings_requested;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn settings_flag_is_recognized_in_any_position() {
        assert!(settings_requested(&args(&["--settings"])));
        assert!(settings_requested(&args(&["--settings", "--other"])));
        assert!(!settings_requested(&args(&[])));
        assert!(!settings_requested(&args(&["--get"])));
        assert!(!settings_requested(&args(&[
            "--set",
            "fancyzones_shiftDrag=true"
        ])));
        assert!(!settings_requested(&args(&["settings"])));
    }
}
