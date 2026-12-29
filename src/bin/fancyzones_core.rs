//! FancyZones 本体二进制（Rust 重写版）：入口委托共享库中的 `fzcore::app`。

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    {
        let args: Vec<String> = std::env::args_os()
            .skip(1)
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        std::process::exit(rust_fancyzones::fzcore::app::run(&args));
    }
    #[cfg(not(windows))]
    {
        println!("rust-rust-fancyzones-core is only available on Windows");
    }
}
