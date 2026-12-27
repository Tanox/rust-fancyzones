//! 发布前验签链路本地 HTTP 镜像演练（Windows）：
//! 覆盖正常验签、签名篡改、签名缺失与归档篡改四种场景，确认生产 fail-closed 行为。

#[path = "drill_fixtures.rs"]
mod fixtures;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::super::{prepare, Asset, Release, Stage, UpdateInfo, Version};
use fixtures::{BAD_ZIP, GOOD_SIG_B64, GOOD_ZIP, SUMS};

fn tampered_sig() -> String {
    let mut s = GOOD_SIG_B64.to_string();
    let first = if s.starts_with('A') { 'B' } else { 'A' };
    s.replace_range(0..1, &first.to_string());
    s
}

/// 启动本机 HTTP 镜像，按路径返回四场景的归档、校验清单与签名。
fn start_mirror() -> (u16, Arc<AtomicBool>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let handle = std::thread::spawn(move || {
        let bad_sig = tampered_sig();
        while !flag.load(Ordering::Relaxed) {
            let (mut stream, _) = match listener.accept() {
                Ok(v) => v,
                Err(_) => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    continue;
                }
            };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let mut buf = [0u8; 1024];
            let mut n = 0;
            while n < buf.len() {
                match stream.read(&mut buf[n..]) {
                    Ok(0) | Err(_) => break,
                    Ok(k) => {
                        n += k;
                        if buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                            break;
                        }
                    }
                }
            }
            let req = String::from_utf8_lossy(&buf[..n]);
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
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body);
        }
    });
    (port, stop, handle)
}

fn info(port: u16, scene: &str, with_sig: bool) -> UpdateInfo {
    let root = format!("http://127.0.0.1:{port}/{scene}");
    let asset = |name: &str| Asset {
        name: name.to_string(),
        url: format!("{root}/{name}"),
        size: 0,
        digest: None,
    };
    UpdateInfo {
        release: Release {
            version: Version::parse("0.0.0").unwrap(),
            tag: "v0.0.0".into(),
            html_url: String::new(),
            assets: vec![],
        },
        asset: asset("test.zip"),
        checksum_asset: Some(asset("SHA256SUMS.txt")),
        signature_asset: with_sig.then(|| asset("SHA256SUMS.txt.sig")),
    }
}

fn workdir(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "fz-drill-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

#[test]
fn prepare_verifies_signature_before_checksum() {
    let (port, stop, handle) = start_mirror();
    let run = |scene: &str, with_sig: bool| {
        let work = workdir(scene);
        let result = prepare(
            &info(port, scene, with_sig),
            &work,
            &mut |_: Stage, _, _| true,
        );
        (result, work)
    };
    let (ok, ok_work) = run("ok", true);
    let extracted = ok.unwrap();
    assert!(extracted.join("FancyZonesTray.exe").is_file());
    assert!(extracted.join("FancyZonesCore.exe").is_file());
    assert!(extracted.join("PowerToys.FancyZonesEditor.exe").is_file());
    let _ = std::fs::remove_dir_all(&ok_work);

    let (err, work) = run("tampered_sig", true);
    let e = err.unwrap_err();
    assert!(e.contains("验签失败"), "实际错误：{e}");
    let _ = std::fs::remove_dir_all(&work);
    let (err, work) = run("missing_sig", false);
    let e = err.unwrap_err();
    assert!(e.contains("缺少签名文件"), "实际错误：{e}");
    let _ = std::fs::remove_dir_all(&work);
    let (err, work) = run("tampered_archive", true);
    assert!(err.unwrap_err().contains("SHA256"));
    let _ = std::fs::remove_dir_all(&work);

    stop.store(true, Ordering::Relaxed);
    handle.join().unwrap();
}
