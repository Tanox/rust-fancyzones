//! 发布前验签链路本地 HTTP 镜像演练（Windows）：
//! 覆盖正常验签、签名篡改、签名缺失与归档篡改四种场景，确认生产 fail-closed 行为。

#[path = "drill_fixtures.rs"]
mod fixtures;
#[path = "drill_server.rs"]
mod server;

use super::super::feed::{Asset, Release};
use super::super::{prepare, Stage, UpdateInfo, Version};
use server::{Mirror, TempDir};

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

fn workdir(tag: &str) -> TempDir {
    TempDir(std::env::temp_dir().join(format!(
        "fz-drill-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    )))
}

fn run(
    mirror: &Mirror,
    scene: &str,
    with_sig: bool,
) -> (Result<std::path::PathBuf, String>, TempDir) {
    let work = workdir(scene);
    let result = prepare(
        &info(mirror.port, scene, with_sig),
        &work.0,
        &mut |_: Stage, _, _| true,
    );
    (result, work)
}

#[test]
fn prepare_verifies_signature_before_checksum() {
    let mirror = Mirror::start();

    let (ok, _ok_work) = run(&mirror, "ok", true);
    let extracted = ok.unwrap_or_else(|e| panic!("ok 场景失败：{e}"));
    assert!(extracted.join("rust-fancyzones.exe").is_file());
    assert!(extracted.join("rust-rust-fancyzones-core.exe").is_file());
    assert!(extracted.join("rust-rust-fancyzones-editor.exe").is_file());

    let (err, _work) = run(&mirror, "tampered_sig", true);
    let e = err.unwrap_err();
    assert!(e.contains("验签失败"), "实际错误：{e}");

    let (err, _work) = run(&mirror, "missing_sig", false);
    let e = err.unwrap_err();
    assert!(e.contains("缺少签名文件"), "实际错误：{e}");

    let (err, _work) = run(&mirror, "tampered_archive", true);
    let e = err.unwrap_err();
    assert!(e.contains("SHA256"), "实际错误：{e}");
}
