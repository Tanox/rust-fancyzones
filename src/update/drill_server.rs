//! 验签演练用本机 HTTP 镜像与 RAII 清理：每个连接独立线程处理，避免并发读取截断。

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::fixtures::{BAD_ZIP, GOOD_SIG_B64, GOOD_ZIP, SUMS};

/// 启动镜像；`Drop` 时停止监听并等待服务线程退出。
pub(super) struct Mirror {
    pub port: u16,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Mirror {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || {
            let bad_sig = tampered_sig();
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let bad_sig = bad_sig.clone();
                        std::thread::spawn(move || serve(stream, &bad_sig));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(5)),
                }
            }
        });
        Self {
            port,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for Mirror {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// 临时工作目录：出作用域自动清理。
pub(super) struct TempDir(pub PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tampered_sig() -> String {
    let mut s = GOOD_SIG_B64.to_string();
    let first = if s.starts_with('A') { 'B' } else { 'A' };
    s.replace_range(0..1, &first.to_string());
    s
}

fn serve(mut stream: TcpStream, bad_sig: &str) {
    // accept 返回的套接字可能继承监听者的非阻塞模式，显式切回阻塞并限制读超时
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 16 * 1024 {
                    break;
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::Interrupted
                        | std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::TimedOut
                ) =>
            {
                if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 16 * 1024 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let req = String::from_utf8_lossy(&buf);
    let path = req
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .nth(1)
        .unwrap_or("");
    let body: &[u8] = match path {
        "/ok/test.zip" | "/missing_sig/test.zip" | "/tampered_sig/test.zip" => GOOD_ZIP,
        "/tampered_archive/test.zip" => BAD_ZIP,
        "/ok/SHA256SUMS.txt"
        | "/missing_sig/SHA256SUMS.txt"
        | "/tampered_sig/SHA256SUMS.txt"
        | "/tampered_archive/SHA256SUMS.txt" => SUMS.as_bytes(),
        "/ok/SHA256SUMS.txt.sig" | "/tampered_archive/SHA256SUMS.txt.sig" => {
            GOOD_SIG_B64.as_bytes()
        }
        "/tampered_sig/SHA256SUMS.txt.sig" => bad_sig.as_bytes(),
        _ => b"",
    };
    let status = if body.is_empty() {
        "404 Not Found"
    } else {
        "200 OK"
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let mut response = Vec::with_capacity(head.len() + body.len());
    response.extend_from_slice(head.as_bytes());
    response.extend_from_slice(body);
    let _ = stream.write_all(&response);
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Write);
}
