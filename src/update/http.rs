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

/// 该 URL 是否允许明文 HTTP：转发到统一信任策略，Unix 的 curl 实现据此决定协议参数。
/// 判定口径必须与 `validate_url` 一致（按 URL 判回环，而非全局布尔），否则会出现
/// 「校验放行但 curl 拒绝」或反之的错配。
#[cfg_attr(windows, allow(dead_code))]
pub(super) fn http_allowed_for(url: &str) -> bool {
    super::policy::http_allowed(url)
}

fn validate_url(url: &str) -> Result<(), String> {
    validate_url_with(url, super::policy::http_allowed(url))
}

fn validate_url_with(url: &str, allow_http: bool) -> Result<(), String> {
    if url.starts_with("https://") {
        return Ok(());
    }
    if url.starts_with("http://") {
        return if allow_http {
            Ok(())
        } else {
            Err("更新地址必须使用 HTTPS（仅调试构建允许回环 HTTP 演练）".into())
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
