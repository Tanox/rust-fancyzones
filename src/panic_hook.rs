//! 统一 panic 现场记录：三角色共享入口安装一次；release 配置为 `panic="abort"`，
//! 不使用 `catch_unwind`，钩子在进程 abort 前把角色、版本、位置与回溯落盘。

use std::io::Write;
use std::sync::Once;

static INSTALLED: Once = Once::new();

pub(crate) fn install() {
    INSTALLED.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let args: Vec<String> = std::env::args().skip(1).collect();
            let (role, _) = crate::role::split(&args);
            let location = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                .unwrap_or_else(|| "unknown".into());
            let backtrace = std::backtrace::Backtrace::force_capture();
            let message = format!(
                "[{}] panic role={role:?} version={} location={location} payload={info}\n{backtrace}\n",
                std::process::id(),
                env!("CARGO_PKG_VERSION")
            );
            let dir = crate::store::config_dir().join("Logs");
            if std::fs::create_dir_all(&dir).is_ok() {
                if let Ok(mut file) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("rust-fancyzones-panic.log"))
                {
                    let _ = file.write_all(message.as_bytes());
                }
            }
            #[cfg(windows)]
            crate::platform::out(&message);
            #[cfg(not(windows))]
            eprint!("{message}");
        }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_is_idempotent_and_does_not_panic() {
        install();
        install();
    }
}
