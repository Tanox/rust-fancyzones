//! 更新信任策略：发布构建强制 HTTPS 与验签；仅调试构建允许本地回环演练关闭保护。

/// 本地演练开关仅在调试构建生效；发布构建恒为 `false`，避免环境变量绕过信任链。
#[cfg(debug_assertions)]
pub(super) fn insecure_test_mode() -> bool {
    insecure_test_mode_from_env(std::env::var("RUST_FANCYZONES_UPDATE_ALLOW_INSECURE").ok())
}

/// 本地演练开关仅在调试构建生效；发布构建恒为 `false`，避免环境变量绕过信任链。
#[cfg(not(debug_assertions))]
pub(super) fn insecure_test_mode() -> bool {
    false
}

#[cfg(any(debug_assertions, test))]
fn insecure_test_mode_from_env(value: Option<String>) -> bool {
    value.as_deref() == Some("1")
}

/// 是否允许明文 HTTP：仅调试构建放行本地回环地址（本地演练镜像），发布构建恒为 false。
#[cfg(debug_assertions)]
pub(super) fn http_allowed(url: &str) -> bool {
    url.strip_prefix("http://")
        .is_some_and(|rest| is_loopback_host(authority(rest)))
}

/// 是否允许明文 HTTP：仅调试构建放行本地回环地址（本地演练镜像），发布构建恒为 false。
#[cfg(not(debug_assertions))]
pub(super) fn http_allowed(url: &str) -> bool {
    let _ = url;
    false
}

/// 判断 WinHTTP 连接的主机是否为回环地址，避免本机演练请求被系统代理拦截。
pub(super) fn is_loopback_host(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if host.eq_ignore_ascii_case("localhost") || host.eq_ignore_ascii_case("::1") {
        return true;
    }
    let mut parts = host.split('.');
    let Ok(first) = parts.next().unwrap_or("").parse::<u8>() else {
        return false;
    };
    if first != 127 {
        return false;
    }
    let mut count = 1;
    for part in parts {
        if part.parse::<u8>().is_err() {
            return false;
        }
        count += 1;
    }
    count == 4
}

#[cfg(any(debug_assertions, test))]
fn authority(rest: &str) -> &str {
    let host_port = rest.split('/').next().unwrap_or("");
    // 拒绝 userinfo 形式，避免借回环字符串绕过主机判定
    if host_port.contains('@') {
        return "";
    }
    match host_port.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => host_port,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insecure_mode_requires_explicit_opt_out_in_debug_only() {
        if cfg!(debug_assertions) {
            assert!(insecure_test_mode_from_env(Some("1".into())));
        } else {
            std::env::set_var("RUST_FANCYZONES_UPDATE_ALLOW_INSECURE", "1");
            assert!(!insecure_test_mode());
        }
        assert!(!insecure_test_mode_from_env(Some("true".into())));
        assert!(!insecure_test_mode_from_env(Some("0".into())));
        assert!(!insecure_test_mode_from_env(None));
    }

    #[test]
    fn loopback_detection_rejects_spoofed_hosts() {
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("[::1]"));
        assert!(is_loopback_host("localhost"));
        assert!(!is_loopback_host("127.0.0.1.evil.invalid"));
        assert!(!is_loopback_host("example.invalid"));
        assert!(authority("localhost:8080/a") == "localhost");
        assert!(authority("127.0.0.1@evil.invalid/a").is_empty());
    }

    #[test]
    fn http_allowed_only_for_loopback_in_debug_mode() {
        assert_eq!(
            http_allowed("http://127.0.0.1:8080/file.zip"),
            cfg!(debug_assertions)
        );
        assert!(!http_allowed("http://example.invalid/file.zip"));
        assert!(!http_allowed("https://example.invalid/file.zip"));
    }
}
