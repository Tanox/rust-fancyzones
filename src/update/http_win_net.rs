//! WinHTTP 句柄、URL 解析与宽字符串辅助。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Networking::WinHttp::*;

pub(super) struct Url {
    pub(super) secure: bool,
    pub(super) host: String,
    pub(super) port: u16,
    pub(super) path: String,
}

pub(super) fn parse_url(url: &str) -> Result<Url, String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| format!("无效 URL：{url}"))?;
    let secure = match scheme.to_ascii_lowercase().as_str() {
        "https" => true,
        "http" => false,
        _ => return Err(format!("不支持的协议：{scheme}")),
    };
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].to_string()),
        None => (rest, "/".to_string()),
    };
    let (host, port) = split_host_port(authority, secure)?;
    if host.is_empty() {
        return Err(format!("URL 缺少主机名：{url}"));
    }
    Ok(Url {
        secure,
        host,
        port,
        path,
    })
}

/// 拆分 `host[:port]`，支持 IPv6 字面量（`[::1]` 与 `[::1]:8080`）。
/// 返回的主机名去掉方括号，`WinHttpConnect` 只接受裸地址。
fn split_host_port(authority: &str, secure: bool) -> Result<(String, u16), String> {
    let default_port = if secure { 443 } else { 80 };
    let invalid = || format!("无效的 URL 主机：{authority}");
    if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']').ok_or_else(invalid)?;
        if host.is_empty() {
            return Err(invalid());
        }
        let port = match after {
            "" => default_port,
            _ => {
                let port = after.strip_prefix(':').ok_or_else(invalid)?;
                port.parse::<u16>()
                    .map_err(|_| format!("无效端口：{port}"))?
            }
        };
        return Ok((host.to_string(), port));
    }
    match authority.rsplit_once(':') {
        Some((host, port)) => Ok((
            host.to_string(),
            port.parse::<u16>()
                .map_err(|_| format!("无效端口：{port}"))?,
        )),
        None => Ok((authority.to_string(), default_port)),
    }
}

pub(super) struct Handle(*mut c_void);

impl Handle {
    pub(super) fn new(ptr: *mut c_void, what: &str) -> Result<Self, String> {
        if ptr.is_null() {
            // SAFETY: 无入参；只在刚失败的 WinHTTP 调用之后紧邻读取，错误码才有意义。
            let code = unsafe { GetLastError().0 };
            Err(format!("{what} 失败（WinHTTP 错误 {code}）"))
        } else {
            Ok(Self(ptr))
        }
    }
    pub(super) fn raw(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` 是本句柄独占的 WinHTTP 句柄（`new` 时非空才构造出本结构体），
            // `Drop` 里只关一次，之后不再使用。
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

pub(super) fn query_u32(request: *mut c_void, info: u32) -> Option<u32> {
    let mut value = 0u32;
    let mut len = std::mem::size_of::<u32>() as u32;
    // SAFETY: `value` / `len` 都是本栈帧局部量，`len` 初值为 `size_of::<u32>()`；
    // 系统按该长度写入，长度不足返回失败、按「未取到」处理。
    unsafe {
        WinHttpQueryHeaders(
            request,
            info,
            PCWSTR::null(),
            Some(&mut value as *mut u32 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
        .ok()?;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::parse_url;

    #[test]
    fn parses_hosts_ports_and_ipv6_literals() {
        let url = parse_url("https://example.invalid/a").unwrap();
        assert_eq!(url.host, "example.invalid");
        assert_eq!(url.port, 443);
        assert_eq!(url.path, "/a");
        assert!(url.secure);

        let url = parse_url("http://127.0.0.1:8080/x").unwrap();
        assert_eq!(
            (url.host.as_str(), url.port, url.secure),
            ("127.0.0.1", 8080, false)
        );

        // IPv6 字面量：有端口与无端口都要能拆开，且主机名不含方括号
        let url = parse_url("https://[::1]/x").unwrap();
        assert_eq!((url.host.as_str(), url.port), ("::1", 443));
        let url = parse_url("https://[::1]:8443/x").unwrap();
        assert_eq!((url.host.as_str(), url.port), ("::1", 8443));

        assert!(parse_url("https://[::1/x").is_err());
        assert!(parse_url("ftp://example.invalid/x").is_err());
        assert!(parse_url("https:///x").is_err());
    }
}
