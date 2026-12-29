//! 排除应用判定（从 `settings_load.rs` 拆出）：进程名匹配与窗口标题回退。

use super::Settings;

impl Settings {
    /// 进程可执行文件名是否在排除列表（忽略大小写，兼容带不带 `.exe`）。
    pub fn is_excluded(&self, exe_name: &str) -> bool {
        let lower = exe_name.to_ascii_lowercase();
        let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
        self.excluded_apps.iter().any(|entry| {
            let item = entry.strip_suffix(".exe").unwrap_or(entry);
            item == stem
        })
    }

    /// 窗口标题是否包含排除项（对齐上游 `check_excluded_app_with_title`，忽略大小写）。
    pub fn is_excluded_by_title(&self, title: &str) -> bool {
        if title.is_empty() {
            return false;
        }
        let lower = title.to_lowercase();
        self.excluded_apps
            .iter()
            .any(|entry| !entry.is_empty() && lower.contains(entry.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::Settings;

    #[test]
    fn title_match_is_case_insensitive() {
        let settings = Settings {
            excluded_apps: vec!["notepad".into(), "wechat.exe".into()],
            ..Settings::default()
        };
        assert!(settings.is_excluded_by_title("无标题 - Notepad"));
        assert!(settings.is_excluded_by_title("WeChat.exe 登录"));
        assert!(!settings.is_excluded_by_title("Visual Studio Code"));
        assert!(!settings.is_excluded_by_title(""));
    }
}
