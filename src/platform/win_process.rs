//! Windows 进程名匹配辅助（纯字符串逻辑，便于单元测试）。
//!
//! `PROCESSENTRY32W.szExeFile` 实际含扩展名（如 `PowerToys.FancyZones.exe`），
//! 而调用方通常传不带扩展名的进程名（如 `PowerToys.FancyZones`）。

/// 判断进程映像名 `exe_file` 是否匹配调用方给出的 `name`。
/// 兼容带/不带 `.exe` 两种写法，大小写不敏感；空名不匹配任何进程。
pub fn exe_name_matches(exe_file: &str, name: &str) -> bool {
    if name.is_empty() || exe_file.is_empty() {
        return false;
    }
    if exe_file.eq_ignore_ascii_case(name) {
        return true;
    }
    !name.to_ascii_lowercase().ends_with(".exe")
        && format!("{name}.exe").eq_ignore_ascii_case(exe_file)
}

#[cfg(test)]
mod tests {
    use super::exe_name_matches;

    #[test]
    fn matches_name_without_extension() {
        assert!(exe_name_matches(
            "PowerToys.FancyZones.exe",
            "PowerToys.FancyZones"
        ));
        assert!(exe_name_matches(
            "powertoys.fancyzones.EXE",
            "PowerToys.FancyZones"
        ));
    }

    #[test]
    fn matches_name_with_extension() {
        assert!(exe_name_matches(
            "PowerToys.FancyZones.exe",
            "PowerToys.FancyZones.exe"
        ));
        assert!(exe_name_matches(
            "PowerToys.FancyZones.exe",
            "PowerToys.FancyZones.EXE"
        ));
    }

    #[test]
    fn rejects_other_processes_and_empty() {
        assert!(!exe_name_matches(
            "rust-fancyzones.exe",
            "PowerToys.FancyZones"
        ));
        assert!(!exe_name_matches(
            "PowerToys.rust-rust-fancyzones-editor.exe",
            "PowerToys.FancyZones"
        ));
        assert!(!exe_name_matches(
            "PowerToys.FancyZones",
            "PowerToys.FancyZones.exe"
        ));
        assert!(!exe_name_matches("PowerToys.FancyZones.exe", ""));
        assert!(!exe_name_matches("", "PowerToys.FancyZones"));
    }

    /// 真进程表验证：用当前测试进程自身的映像名（带/不带 `.exe`）都应命中。
    #[test]
    fn finds_current_process_in_snapshot() {
        let exe = std::env::current_exe().expect("current_exe");
        let file_name = exe.file_name().and_then(|s| s.to_str()).expect("file name");
        let lower = file_name.to_ascii_lowercase();
        let stem = if lower.ends_with(".exe") {
            &file_name[..file_name.len() - 4]
        } else {
            file_name
        };
        let pid = std::process::id();
        assert!(crate::platform::pids_by_name(stem).contains(&pid));
        assert!(crate::platform::pids_by_name(file_name).contains(&pid));
    }
}
