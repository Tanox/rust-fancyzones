//! Windows WinHTTP 实现（跟随重定向，支持系统代理与 TLS）。

use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Networking::WinHttp::*;

use super::super::CANCELLED;

#[path = "http_win_io.rs"]
mod io;
#[path = "http_win_net.rs"]
mod net;
use crate::platform::wide;
pub use io::{download, get_text};
use net::{parse_url, query_u32, Handle};

fn fetch(
    url: &str,
    max_bytes: u64,
    mut on_chunk: impl FnMut(&[u8]) -> Result<(), String>,
    mut on_progress: impl FnMut(u64, u64) -> bool,
) -> Result<(), String> {
    let parsed = parse_url(url)?;
    let agent = wide(concat!("rust-fancyzones/", env!("CARGO_PKG_VERSION")));
    // 回环地址绕过系统代理，避免本机演练镜像被代理拦截；其余目标走系统代理
    let access_type = if super::super::policy::is_loopback_host(&parsed.host) {
        WINHTTP_ACCESS_TYPE_NO_PROXY
    } else {
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
    };
    // SAFETY: 三个字符串入参要么为空指针、要么指向活到调用返回的宽串（`agent` 是本帧局部量）；
    // 失败返回 NULL，下面交给 `Handle::new` 转成错误，不接管所有权。
    let mut session_ptr = unsafe {
        WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            access_type,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if session_ptr.is_null() && access_type != WINHTTP_ACCESS_TYPE_NO_PROXY {
        // SAFETY: 同上；代理类型的降级重试，句柄仍取自同一活着的 `agent` 宽串。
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
    // SAFETY: `session` 由 `Handle::new` 持有且非空，运行期唯一所有权；两处设置失败都不致命
    // （`policy` 是栈上 `[u8; 4]`，`WinHttpSetOption` 只在本调用内读取）。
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
        // SAFETY: `session` 活着且由 `Handle` 独占；`host_w` 活到本调用返回，失败返回 NULL
        // 由 `Handle::new` 报错。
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
        // SAFETY: 三个宽串（`verb_w`/`path_w`）都是本帧局部量，活到调用返回；可接受类型传空指针；
        // `connect` 由 `Handle` 持有。失败返回 NULL 交由 `Handle::new` 报错。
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
        "User-Agent: rust-fancyzones\r\n",
        "X-GitHub-Api-Version: 2022-11-28\r\n",
        "Accept-Encoding: identity\r\n"
    )
    .encode_utf16()
    .collect();
    // SAFETY: `headers` 是按 UTF-16 单元拼的 `Vec<u16>`，不含结尾 NUL、长度即切片长度；
    // WinHTTP 只在本调用内读取，失败仅意味着头未加上，不影响后续请求。
    unsafe {
        let _ = WinHttpAddRequestHeaders(
            request.raw(),
            &headers,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        );
    }
    // SAFETY: `request` 由 `Handle` 持有；请求体长度为 0 故传空指针与 NULL 缓冲；
    // 两个调用都用 `?` 直接转错误，不留下半开状态。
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
        // SAFETY: `request` 已收到响应；`available` 是本帧的栈变量，出参生命周期覆盖本调用。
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
        // SAFETY: `buf` 按 `want` 字节新分配、容量足够；`want` 已钳到单次 64 KiB，
        // 也不会超过 `available`；`read` 是栈变量出参。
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

#[cfg(test)]
#[path = "http_win_tests.rs"]
mod tests;
