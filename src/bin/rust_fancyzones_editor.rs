//! 布局编辑器二进制（Rust 原生 Win32 版）：入口委托共享库中的 `editor::run`。

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    {
        let args: Vec<String> = std::env::args_os()
            .skip(1)
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        std::process::exit(rust_fancyzones::run_editor(&args));
    }
    #[cfg(not(windows))]
    {
        println!("rust-rust-fancyzones-editor is only available on Windows");
    }
}
