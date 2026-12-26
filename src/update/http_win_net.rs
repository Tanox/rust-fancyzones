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

pub(super) struct Handle(*mut c_void);

impl Handle {
    pub(super) fn new(ptr: *mut c_void, what: &str) -> Result<Self, String> {
        if ptr.is_null() {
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
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Win32 宽字符串必须以 NUL 结尾，所有传给 WinHTTP 的指针都依赖它。
pub(super) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn query_u32(request: *mut c_void, info: u32) -> Option<u32> {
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
