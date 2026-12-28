//! 托盘二进制入口：命令行分发、更新助手、单实例互斥量与托盘启动。

/// 托盘进程入口。
pub fn run_tray() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .collect();

    #[cfg(windows)]
    windows_entry(&args);
    #[cfg(not(windows))]
    crate::cross_platform::run(&args);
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
                "未知参数: {bad}\n支持：--get / --set / --sethotkey / --layouts / --monitors / --apply-layout / --restore-applied / --path / --check-update / --update / --settings\n"
            ));
            return;
        }
    }

    unsafe {
        let name = platform::wide("Local\\FancyZonesTray_SingleInstance");
        match CreateMutexW(None, true, PCWSTR(name.as_ptr())) {
            Ok(handle) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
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
    tray::run(args.iter().any(|a| a == "--settings"));
}
