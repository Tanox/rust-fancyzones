//! 更新下载 HTTP 抽象：Windows 用 WinHTTP，macOS/Linux 用系统 curl。

use std::path::Path;

#[cfg(windows)]
#[path = "http_win.rs"]
mod imp;
#[cfg(not(windows))]
#[path = "http_unix.rs"]
mod imp;

pub fn get_text(url: &str) -> Result<String, String> {
    validate_url(url)?;
    imp::get_text(url)
}

/// 下载到 `dest`；`progress(done, total)` 返回 false 表示取消（返回 `CANCELLED`）。
pub fn download(
    url: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    validate_url(url)?;
    imp::download(url, dest, progress)
}

/// 发布构建默认只允许 HTTPS；本地端到端测试（`FANCYZONES_UPDATE_URL=http://...`）
/// 需显式设置 `FANCYZONES_UPDATE_ALLOW_INSECURE=1`。调试构建放行 HTTP。
fn insecure_http_allowed() -> bool {
    #[cfg(debug_assertions)]
    {
        true
    }
    #[cfg(not(debug_assertions))]
    {
        std::env::var("FANCYZONES_UPDATE_ALLOW_INSECURE")
            .ok()
            .as_deref()
            == Some("1")
    }
}

/// curl 协议限制参数：与 `validate_url` 的 HTTPS 约束一致，禁止借 URL 或重定向切换到其它协议。
/// 仅 Unix 的 curl 实现使用，Windows 下保留以备单测覆盖。
#[cfg_attr(windows, allow(dead_code))]
pub(super) fn curl_protocol_args(allow_http: bool) -> [&'static str; 4] {
    if allow_http {
        ["--proto", "=http,https", "--proto-redir", "=http,https"]
    } else {
        ["--proto", "=https", "--proto-redir", "=https"]
    }
}

fn validate_url(url: &str) -> Result<(), String> {
    validate_url_with(url, insecure_http_allowed())
}

fn validate_url_with(url: &str, allow_http: bool) -> Result<(), String> {
    if url.starts_with("https://") {
        return Ok(());
    }
    if url.starts_with("http://") {
        return if allow_http {
            Ok(())
        } else {
            Err(
                "更新地址必须使用 HTTPS（本地测试需设置 FANCYZONES_UPDATE_ALLOW_INSECURE=1）"
                    .into(),
            )
        };
    }
    Err(format!("不支持的更新地址：{url}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_https_unless_explicitly_allowed() {
        assert!(validate_url_with("https://example.invalid/a", false).is_ok());
        assert!(validate_url_with("http://127.0.0.1:8080/a", false).is_err());
        assert!(validate_url_with("http://127.0.0.1:8080/a", true).is_ok());
        assert!(validate_url_with("ftp://example.invalid/a", true).is_err());
    }

    #[test]
    fn curl_protocol_args_follow_https_policy() {
        assert_eq!(
            curl_protocol_args(false),
            ["--proto", "=https", "--proto-redir", "=https"]
        );
        assert_eq!(
            curl_protocol_args(true),
            ["--proto", "=http,https", "--proto-redir", "=http,https"]
        );
    }
}
