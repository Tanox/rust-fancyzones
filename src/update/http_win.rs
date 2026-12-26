//! Windows WinHTTP 实现（跟随重定向，支持系统代理与 TLS）。

use std::ffi::c_void;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Networking::WinHttp::*;

use super::super::{CANCELLED, MAX_ARCHIVE_BYTES};

const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

struct Url {
    secure: bool,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(url: &str) -> Result<Url, String> {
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
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse::<u16>().map_err(|_| format!("无效端口：{p}"))?,
        ),
        None => (authority.to_string(), if secure { 443 } else { 80 }),
    };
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

struct Handle(*mut c_void);

impl Handle {
    fn new(ptr: *mut c_void, what: &str) -> Result<Self, String> {
        if ptr.is_null() {
            let code = unsafe { GetLastError().0 };
            Err(format!("{what} 失败（WinHTTP 错误 {code}）"))
        } else {
            Ok(Self(ptr))
        }
    }
    fn raw(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Win32 宽字符串必须以 NUL 结尾，所有传给 WinHTTP 的指针都依赖它。
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn query_u32(request: *mut c_void, info: u32) -> Option<u32> {
    let mut value = 0u32;
    let mut len = std::mem::size_of::<u32>() as u32;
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

fn fetch(
    url: &str,
    max_bytes: u64,
    mut on_chunk: impl FnMut(&[u8]) -> Result<(), String>,
    mut on_progress: impl FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    let parsed = parse_url(url)?;
    let agent = wide(concat!("FancyZonesTray/", env!("CARGO_PKG_VERSION")));
    let mut session_ptr = unsafe {
        WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if session_ptr.is_null() {
        session_ptr = unsafe {
            WinHttpOpen(
                PCWSTR(agent.as_ptr()),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        };
    }
    let session = Handle::new(session_ptr, "WinHttpOpen")?;
    unsafe {
        let _ = WinHttpSetTimeouts(session.raw(), 15_000, 15_000, 60_000, 60_000);
        // GitHub Release 资产会 302 到对象存储，必须显式允许跟随重定向
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_DEFAULT.to_le_bytes();
        let _ = WinHttpSetOption(
            Some(session.raw()),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&policy),
        );
    }

    let host_w = wide(&parsed.host);
    let connect = Handle::new(
        unsafe { WinHttpConnect(session.raw(), PCWSTR(host_w.as_ptr()), parsed.port, 0) },
        "WinHttpConnect",
    )?;
    let verb_w = wide("GET");
    let path_w = wide(&parsed.path);
    let flags = if parsed.secure {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    let request = Handle::new(
        unsafe {
            WinHttpOpenRequest(
                connect.raw(),
                PCWSTR(verb_w.as_ptr()),
                PCWSTR(path_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                flags,
            )
        },
        "WinHttpOpenRequest",
    )?;

    // AddRequestHeaders 用切片长度作为头长度，不能带结尾 NUL
    let headers: Vec<u16> = concat!(
        "Accept: application/vnd.github+json\r\n",
        "User-Agent: FancyZonesTray\r\n",
        "X-GitHub-Api-Version: 2022-11-28\r\n",
        "Accept-Encoding: identity\r\n"
    )
    .encode_utf16()
    .collect();
    unsafe {
        let _ = WinHttpAddRequestHeaders(
            request.raw(),
            &headers,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        );
    }
    unsafe {
        WinHttpSendRequest(request.raw(), None, None, 0, 0, 0)
            .map_err(|e| format!("发送请求失败（WinHTTP 错误 0x{:08X}）", e.code().0))?;
        WinHttpReceiveResponse(request.raw(), std::ptr::null_mut())
            .map_err(|e| format!("接收响应失败（WinHTTP 错误 0x{:08X}）", e.code().0))?;
    }

    let status = query_u32(
        request.raw(),
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
    )
    .unwrap_or(0);
    if !(200..300).contains(&status) {
        return Err(format!("更新服务器返回 HTTP {status}"));
    }
    let total = query_u32(
        request.raw(),
        WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
    )
    .unwrap_or(0) as u64;
    if total > max_bytes {
        return Err("响应体超过大小上限".into());
    }
    if !on_progress(0, total) {
        return Err(CANCELLED.into());
    }

    let mut done = 0u64;
    loop {
        let mut available = 0u32;
        unsafe {
            WinHttpQueryDataAvailable(request.raw(), &mut available)
                .map_err(|e| format!("读取响应失败（WinHTTP 错误 0x{:08X}）", e.code().0))?;
        }
        if available == 0 {
            break;
        }
        let want = available.min(64 * 1024);
        let mut buf = vec![0u8; want as usize];
        let mut read = 0u32;
        unsafe {
            WinHttpReadData(
                request.raw(),
                buf.as_mut_ptr() as *mut c_void,
                want,
                &mut read,
            )
            .map_err(|e| format!("读取响应失败（WinHTTP 错误 0x{:08X}）", e.code().0))?;
        }
        if read == 0 {
            break;
        }
        buf.truncate(read as usize);
        done += u64::from(read);
        if done > max_bytes {
            return Err("响应体超过大小上限".into());
        }
        on_chunk(&buf)?;
        if !on_progress(done, total) {
            return Err(CANCELLED.into());
        }
    }
    Ok(())
}

pub fn get_text(url: &str) -> Result<String, String> {
    let mut data = Vec::new();
    fetch(
        url,
        MAX_TEXT_BYTES as u64,
        |chunk| {
            if data.len() + chunk.len() > MAX_TEXT_BYTES {
                return Err("更新信息响应过大".into());
            }
            data.extend_from_slice(chunk);
            Ok(())
        },
        |_, _| true,
    )?;
    String::from_utf8(data).map_err(|e| format!("更新信息不是有效 UTF-8：{e}"))
}

pub fn download(
    url: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    let mut file = File::create(dest).map_err(|e| format!("无法创建下载文件：{e}"))?;
    let result = fetch(
        url,
        MAX_ARCHIVE_BYTES,
        |chunk| {
            file.write_all(chunk)
                .map_err(|e| format!("写入下载文件失败：{e}"))
        },
        progress,
    );
    drop(file);
    if let Err(err) = result {
        let _ = std::fs::remove_file(dest);
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_https_and_http_urls() {
        let https = parse_url("https://api.github.com/repos/Tanox/rust-fancyzones/releases/latest")
            .unwrap();
        assert!(https.secure);
        assert_eq!(https.host, "api.github.com");
        assert_eq!(https.port, 443);
        assert_eq!(https.path, "/repos/Tanox/rust-fancyzones/releases/latest");

        let local = parse_url("http://127.0.0.1:8080/feed.json?x=1").unwrap();
        assert!(!local.secure);
        assert_eq!(local.host, "127.0.0.1");
        assert_eq!(local.port, 8080);
        assert_eq!(local.path, "/feed.json?x=1");

        assert!(parse_url("ftp://example.invalid/a").is_err());
        assert!(parse_url("http:///nohost").is_err());
    }
}
