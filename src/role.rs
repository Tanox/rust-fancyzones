//! 单一可执行文件的角色分发：托盘为默认角色，`--core` / `--editor` 切换为本体与编辑器。
//! 三个角色共用同一枚 `rust-fancyzones.exe`，启动时按首个参数选择入口。

/// 内部角色开关：由本程序自己拉起子进程时传入，不是面向用户的命令行参数。
pub(crate) const CORE_FLAG: &str = "--core";
pub(crate) const EDITOR_FLAG: &str = "--editor";

/// 本体隐藏窗口类名（用于按窗口识别/结束本体进程）。
#[cfg(windows)]
pub(crate) const CORE_WINDOW_CLASS: &str = "rust-fancyzones-core-window";
/// 编辑器主窗口类名（用于按窗口识别/结束编辑器进程）。
#[cfg(windows)]
pub(crate) const EDITOR_WINDOW_CLASS: &str = "rust-fancyzones-editor-wnd";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Tray,
    Core,
    Editor,
}

/// 只看首个参数决定角色；角色开关之后的参数原样交给对应入口。
pub(crate) fn split(args: &[String]) -> (Role, &[String]) {
    match args.first().map(String::as_str) {
        Some(flag) if flag == CORE_FLAG => (Role::Core, &args[1..]),
        Some(flag) if flag == EDITOR_FLAG => (Role::Editor, &args[1..]),
        _ => (Role::Tray, args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn role_flag_only_counts_as_first_argument() {
        let core_args = args(&["--core", "--version"]);
        let (role, rest) = split(&core_args);
        assert_eq!(role, Role::Core);
        assert_eq!(rest, args(&["--version"]).as_slice());

        let editor_args = args(&["--editor", "--probe"]);
        let (role, rest) = split(&editor_args);
        assert_eq!(role, Role::Editor);
        assert_eq!(rest, args(&["--probe"]).as_slice());

        let only_get = args(&["--get"]);
        let (role, rest) = split(&only_get);
        assert_eq!(role, Role::Tray);
        assert_eq!(rest.len(), 1);

        let only_core = args(&["--core"]);
        let (role, rest) = split(&only_core);
        assert_eq!(role, Role::Core);
        assert!(rest.is_empty());

        let (role, _) = split(&[]);
        assert_eq!(role, Role::Tray);
    }

    #[test]
    fn role_keyword_after_other_args_stays_with_tray() {
        let all = args(&["--settings", "--editor"]);
        let (role, rest) = split(&all);
        assert_eq!(role, Role::Tray);
        assert_eq!(rest, all.as_slice());
    }
}
